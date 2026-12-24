//! Senhas salvas. No Windows são cifradas com a DPAPI: só a mesma conta de
//! usuário, no mesmo computador, consegue abrir. Em outros sistemas não há
//! cofre equivalente, então a senha simplesmente não é gravada.

#[cfg(windows)]
pub const AVAILABLE: bool = true;
#[cfg(not(windows))]
pub const AVAILABLE: bool = false;

#[cfg(windows)]
mod imp {
    use base64::Engine;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    fn run(data: &[u8], protect: bool) -> Option<Vec<u8>> {
        let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        // SAFETY: os ponteiros valem durante a chamada; a saída é copiada e
        // liberada com LocalFree, como a API exige.
        unsafe {
            let ok = if protect {
                CryptProtectData(&input, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
            } else {
                CryptUnprotectData(&input, std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
            };
            if ok == 0 || out.pbData.is_null() {
                return None;
            }
            let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
            LocalFree(out.pbData as _);
            Some(v)
        }
    }

    pub fn seal(plain: &str) -> Option<String> {
        run(plain.as_bytes(), true).map(|v| base64::engine::general_purpose::STANDARD.encode(v))
    }
    pub fn open(sealed: &str) -> Option<String> {
        let raw = base64::engine::general_purpose::STANDARD.decode(sealed).ok()?;
        String::from_utf8(run(&raw, false)?).ok()
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn seal(_: &str) -> Option<String> {
        None
    }
    pub fn open(_: &str) -> Option<String> {
        None
    }
}

pub fn seal(plain: &str) -> String {
    if plain.is_empty() {
        return String::new();
    }
    imp::seal(plain).unwrap_or_default()
}

pub fn open(sealed: &str) -> Option<String> {
    if sealed.is_empty() {
        None
    } else {
        imp::open(sealed)
    }
}
