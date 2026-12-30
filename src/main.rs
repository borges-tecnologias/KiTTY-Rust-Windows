#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod cli;
mod config;
mod conn;
mod i18n;
#[allow(dead_code)]
mod icons;
mod import;
mod logo;
mod secret;
mod tab;
mod term;
mod theme;
mod ui;
mod update;
mod win;

fn main() -> eframe::Result {
    let launch = cli::parse(std::env::args().skip(1));
    let (rgba, size) = logo::icon(64);
    let viewport = egui::ViewportBuilder::default()
        .with_title("KiTTY")
        .with_app_id("kitty-rust")
        .with_decorations(false)
        .with_inner_size([1180.0, 740.0])
        .with_min_inner_size(app::MIN_SIZE)
        .with_icon(egui::IconData { rgba, width: size, height: size });
    let launch = std::cell::Cell::new(Some(launch));
    let run = |renderer| {
        let options = eframe::NativeOptions { viewport: viewport.clone(), centered: true, renderer, ..Default::default() };
        eframe::run_native("KiTTY", options, Box::new(|cc| Ok(Box::new(app::App::new(cc, config::Store::open(), launch.take().unwrap_or_default())))))
    };
    let result = run(eframe::Renderer::Glow);
    // Sem OpenGL 2, como em máquina virtual e Área de Trabalho Remota, a falha
    // vem antes de o programa ser criado. O DirectX 12 funciona até sem placa.
    #[cfg(windows)]
    let result = result.or_else(|e| match launch.take() {
        Some(l) => {
            launch.set(Some(l));
            run(eframe::Renderer::Wgpu)
        }
        None => Err(e),
    });
    // Sem console, o erro sumiria e o programa pareceria não abrir.
    if let Err(e) = &result {
        i18n::set(config::Store::open().load_settings().lang);
        win::error(&i18n::tf("O KiTTY não conseguiu abrir a janela: {}", "KiTTY could not open its window: {}", e));
    }
    result
}
