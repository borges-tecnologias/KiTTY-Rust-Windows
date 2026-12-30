//! Atualização: compara com a última Release do GitHub, baixa o `.exe` para o
//! lado do programa, confere o SHA-256 e troca um pelo outro. Usa o `curl` que
//! vem no Windows 10 e 11, em outra linha.

use crate::i18n::{t, tf};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PAGE: &str = "https://github.com/borges-tecnologias/KiTTY-Rust-Windows/releases/latest";
const API: &str = "https://api.github.com/repos/borges-tecnologias/KiTTY-Rust-Windows/releases/latest";
const FILES: &str = "https://github.com/borges-tecnologias/KiTTY-Rust-Windows/releases/download/";
/// Nome do executável nas Releases. No computador ele pode ter outro nome.
const ASSET: &str = "KiTTY-Rust.exe";

#[derive(Clone, PartialEq, Debug)]
pub struct Installer {
    url: String,
    sha256: String,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Release {
    pub version: String,
    pub installer: Option<Installer>,
}

impl Release {
    pub fn newer(&self) -> bool {
        numbers(&self.version) > numbers(VERSION)
    }
    /// A resposta mostra sempre a versão instalada e a do GitHub.
    pub fn compare(&self) -> String {
        if self.version == VERSION {
            tf("Você está na versão {}, a mesma versão que está no GitHub.", "You are on version {}, the same version that is on GitHub.", VERSION)
        } else {
            t("Você está na versão {a} e no GitHub está a versão {b}.", "You are on version {a} and GitHub has version {b}.").replace("{a}", VERSION).replace("{b}", &self.version)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Step {
    #[default]
    Idle,
    Checking,
    Downloading,
    Installing,
    /// Instalada; falta reabrir o programa.
    Installed,
}

#[derive(Clone, Default)]
pub struct Status {
    pub step: Step,
    pub latest: Option<Release>,
    pub error: Option<String>,
}

impl Status {
    pub fn busy(&self) -> bool {
        matches!(self.step, Step::Checking | Step::Downloading | Step::Installing)
    }
}

#[derive(Clone)]
pub struct Updater {
    status: Arc<Mutex<Status>>,
    /// Lido ao abrir, porque a troca renomeia o arquivo em uso.
    exe: Option<PathBuf>,
    ctx: egui::Context,
}

impl Updater {
    pub fn new(ctx: &egui::Context) -> Self {
        Self { status: Default::default(), exe: std::env::current_exe().ok(), ctx: ctx.clone() }
    }

    pub fn status(&self) -> Status {
        self.status.lock().unwrap().clone()
    }

    fn set(&self, change: impl FnOnce(&mut Status)) {
        change(&mut self.status.lock().unwrap());
        self.ctx.request_repaint();
    }

    /// Ocupa o atualizador; `false` se já há algo em curso ou instalado.
    fn begin(&self, step: Step) -> bool {
        let mut s = self.status.lock().unwrap();
        let free = s.step == Step::Idle;
        if free {
            (s.step, s.error) = (step, None);
        }
        free
    }

    pub fn check(&self) {
        if !self.begin(Step::Checking) {
            return;
        }
        let me = self.clone();
        std::thread::spawn(move || {
            let found = published_version();
            // Sobra da última troca. Se ainda estiver em uso, sai na próxima vez.
            if let Some(exe) = &me.exe {
                let _ = std::fs::remove_file(beside(exe, ".antigo"));
            }
            me.set(|s| {
                s.step = Step::Idle;
                match found {
                    Ok(r) => s.latest = Some(r),
                    Err(e) => s.error = Some(e),
                }
            });
        });
    }

    pub fn install(&self) {
        let Some(i) = self.status().latest.filter(Release::newer).and_then(|r| r.installer) else { return };
        let Some(exe) = self.exe.clone() else { return };
        if !self.begin(Step::Downloading) {
            return;
        }
        let me = self.clone();
        std::thread::spawn(move || {
            let new = beside(&exe, ".novo");
            let done = writable(&new).and_then(|_| download(&i, &new)).and_then(|_| {
                me.set(|s| s.step = Step::Installing);
                replace(&exe, &new, &i.sha256)
            });
            let _ = std::fs::remove_file(&new);
            me.set(|s| match done {
                Ok(()) => s.step = Step::Installed,
                Err(e) => (s.step, s.error) = (Step::Idle, Some(e)),
            });
        });
    }

    /// Abre a versão recém-instalada; quem chama fecha esta.
    pub fn reopen(&self) -> bool {
        self.exe.as_ref().is_some_and(|e| Command::new(e).stdin(Stdio::null()).spawn().is_ok())
    }
}

fn beside(exe: &Path, suffix: &str) -> PathBuf {
    let mut p = exe.as_os_str().to_owned();
    p.push(suffix);
    p.into()
}

fn curl() -> Command {
    // Caminho completo: um `curl.exe` deixado na pasta do programa não é usado.
    #[cfg(windows)]
    let mut c = Command::new(PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join(r"System32\curl.exe"));
    #[cfg(not(windows))]
    let mut c = Command::new("curl");
    // `-q`: ignora um `.curlrc` do usuário.
    c.args(["-q", "-fsSL", "--proto", "=https", "--connect-timeout", "15", "-A", "kitty-rust"]).stdin(Stdio::null());
    // Sem isto, uma janela preta pisca ao abrir o programa.
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    c
}

/// Última Release publicada, com o executável para este sistema.
fn published_version() -> Result<Release, String> {
    let out = curl().args(["--max-time", "30", "-H", "Accept: application/vnd.github+json", API]).output();
    let failed = || t("Não foi possível consultar o GitHub. Confira a internet e tente de novo.", "Could not reach GitHub. Check the internet and try again.").to_string();
    let out = out.ok().filter(|o| o.status.success()).ok_or_else(failed)?;
    parse(&out.stdout, cfg!(windows)).ok_or_else(|| t("O GitHub respondeu algo inesperado.", "GitHub sent an unexpected reply.").into())
}

fn parse(json: &[u8], windows: bool) -> Option<Release> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    let version = v["tag_name"].as_str()?.trim_start_matches('v').to_string();
    numbers(&version)?;
    let installer = windows.then_some(()).and_then(|_| {
        let a = v["assets"].as_array()?.iter().find(|a| a["name"] == ASSET)?;
        let url = a["browser_download_url"].as_str().filter(|u| u.starts_with(FILES))?.to_string();
        let sha256 = a["digest"].as_str()?.strip_prefix("sha256:").filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))?.to_lowercase();
        Some(Installer { url, sha256 })
    });
    Some(Release { version, installer })
}

/// `X.Y.Z`, só com números.
fn numbers(version: &str) -> Option<[u32; 3]> {
    let n: Option<Vec<u32>> = version.split('.').map(|p| p.bytes().all(|b| b.is_ascii_digit()).then(|| p.parse().ok())?).collect();
    n?.try_into().ok()
}

/// Descobre antes do download se a pasta aceita o arquivo novo.
fn writable(new: &Path) -> Result<(), String> {
    std::fs::File::create(new).map(drop).map_err(|e| tf("O KiTTY não pode gravar na própria pasta. Mova o programa para outra pasta e tente de novo. ({})", "KiTTY cannot write to its own folder. Move the program to another folder and try again. ({})", e))
}

fn download(i: &Installer, file: &Path) -> Result<(), String> {
    // Desiste se a rede parar, mas não apressa uma conexão lenta.
    let ok = curl().args(["--speed-limit", "500", "--speed-time", "30", "-o"]).arg(file).arg(&i.url).status().is_ok_and(|s| s.success());
    ok.then_some(()).ok_or_else(|| t("O download falhou. Confira a internet e tente de novo.", "The download failed. Check the internet and try again.").into())
}

/// Confere `new` e põe no lugar de `exe`. O Windows não apaga um programa
/// aberto, mas deixa renomear: o atual vira `.antigo`.
fn replace(exe: &Path, new: &Path, sha256: &str) -> Result<(), String> {
    let failed = |e: std::io::Error| tf("Não foi possível trocar o programa: {}", "Could not replace the program: {}", e);
    let sum: String = Sha256::digest(std::fs::read(new).map_err(failed)?).iter().map(|b| format!("{b:02x}")).collect();
    if sum != sha256 {
        return Err(t("O arquivo baixado não confere com o do GitHub e não foi instalado.", "The downloaded file does not match the one on GitHub and was not installed.").into());
    }
    let old = beside(exe, ".antigo");
    std::fs::rename(exe, &old).map_err(failed)?;
    std::fs::rename(new, exe).map_err(|e| {
        let _ = std::fs::rename(&old, exe);
        failed(e)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(tag: &str, name: &str, url: &str, digest: &str) -> Vec<u8> {
        serde_json::json!({ "tag_name": tag, "assets": [
            { "name": "outro.exe", "browser_download_url": "https://exemplo.com/outro.exe", "digest": null },
            { "name": name, "browser_download_url": url, "digest": digest },
        ]}).to_string().into_bytes()
    }

    #[test]
    fn only_a_trusted_executable() {
        let sha = format!("sha256:{}", "A1".repeat(32));
        let url = format!("{FILES}v9.10.0/{ASSET}");
        let got = |json: Vec<u8>, windows| parse(&json, windows).unwrap().installer;
        let r = parse(&reply("v9.10.0", ASSET, &url, &sha), true).unwrap();
        assert!(r.newer());
        assert_eq!(r.installer.unwrap().sha256, "a1".repeat(32));
        assert_eq!(got(reply("v9.10.0", ASSET, &url, &sha), false), None);
        assert_eq!(got(reply("v9.10.0", "kitty.exe", &url, &sha), true), None);
        assert_eq!(got(reply("v9.10.0", ASSET, "https://exemplo.com/x.exe", &sha), true), None);
        assert_eq!(got(reply("v9.10.0", ASSET, &url, "sha256:123"), true), None);
        assert!(parse(&reply("v9.10.0/../x", ASSET, &url, &sha), true).is_none());
        assert!(parse(b"<html>", true).is_none());
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert!(numbers("1.10.0") > numbers("1.9.9"));
        assert_eq!(numbers("1.0"), None);
        assert_eq!(numbers("1.0.+1"), None);
        let same = Release { version: VERSION.into(), installer: None };
        assert!(!same.newer());
        assert!(same.compare().contains("mesma versão"));
        let old = Release { version: "0.9.0".into(), installer: None };
        assert!(!old.newer() && old.compare().contains(VERSION) && old.compare().contains("0.9.0"));
    }

    #[test]
    fn replaces_only_with_the_right_file() {
        let dir = std::env::temp_dir().join(format!("kitty-update-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("kitty.exe");
        let new = beside(&exe, ".novo");
        let read = |p: &Path| std::fs::read_to_string(p).unwrap();
        let sha = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"; // "abc"
        std::fs::write(&exe, "atual").unwrap();
        std::fs::write(&new, "trocado").unwrap();
        assert!(replace(&exe, &new, sha).is_err());
        assert_eq!(read(&exe), "atual");
        std::fs::write(&new, "abc").unwrap();
        replace(&exe, &new, sha).unwrap();
        assert_eq!(read(&exe), "abc");
        assert_eq!(read(&beside(&exe, ".antigo")), "atual");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
