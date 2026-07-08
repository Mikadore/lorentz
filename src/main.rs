mod app;
mod physics;
mod render;
mod sim;
mod ui;

use app::App;
use color_eyre::eyre::Result;
use raylib::consts::{GuiControl, GuiDefaultProperty};
use raylib::prelude::*;
use raylib::rgui::RaylibGuiState;
use std::path::PathBuf;
use tracing::{info, warn};

const UI_FONT_SIZE: i32 = 32;

fn main() -> Result<()> {
    color_eyre::install()?;
    init_tracing();

    info!("starting Particle Chamber");

    let (mut rl, thread) = raylib::init()
        .resizable()
        .size(1600, 1000)
        .title("Particle Chamber")
        .build();
    rl.set_target_fps(60);
    info!(
        screen_width = rl.get_screen_width(),
        screen_height = rl.get_screen_height(),
        render_width = rl.get_render_width(),
        render_height = rl.get_render_height(),
        dpi_x = rl.get_window_scale_dpi().x,
        dpi_y = rl.get_window_scale_dpi().y,
        "window initialized"
    );

    let ui_font = load_ui_font(&mut rl, &thread);
    configure_gui(&mut rl, ui_font.as_ref());

    let mut app = App::new(ui_font);

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();

        app.handle_hotkeys(&rl);
        app.update(dt);

        let mut d = rl.begin_drawing(&thread);
        app.draw(&mut d);
    }

    info!("shutdown complete");

    Ok(())
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .compact()
        .with_target(false)
        .with_file(false)
        .with_line_number(false)
        .init();
}

fn load_ui_font(rl: &mut RaylibHandle, thread: &RaylibThread) -> Option<Font> {
    let Some(path) = ui_font_path() else {
        warn!("JetBrains Mono Bold font not found; using raylib default font");
        return None;
    };

    let path_text = path.to_string_lossy();
    match rl.load_font_ex(thread, &path_text, UI_FONT_SIZE, None) {
        Ok(font) => {
            info!(path = %path_text, "loaded UI font");
            Some(font)
        }
        Err(error) => {
            warn!(path = %path_text, ?error, "failed to load UI font; using raylib default font");
            None
        }
    }
}

fn configure_gui(rl: &mut RaylibHandle, font: Option<&Font>) {
    if let Some(font) = font {
        rl.gui_set_font(font);
    }

    rl.gui_set_style(
        GuiControl::DEFAULT,
        GuiDefaultProperty::TEXT_SIZE,
        ui::GUI_TEXT_SIZE,
    );
    rl.gui_set_style(GuiControl::DEFAULT, GuiDefaultProperty::TEXT_SPACING, 1);
}

fn ui_font_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut candidates = Vec::new();

    if let Some(home) = home {
        candidates.push(home.join(".fonts/JetBrainsMonoNerdFontMono-Bold.ttf"));
        candidates.push(home.join(".fonts/JetBrainsMonoNerdFont-Bold.ttf"));
    }

    candidates.extend([
        PathBuf::from("/usr/share/fonts/TTF/JetBrainsMono-Bold.ttf"),
        PathBuf::from("/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Bold.ttf"),
    ]);

    candidates.into_iter().find(|path| path.is_file())
}
