use crate::render::RenderParams;
use crate::sim::{Sim, SimParams};
use raylib::prelude::*;
use raylib::rgui::RaylibDrawGui;

pub const GUI_TEXT_SIZE: i32 = 22;
const HUD_FONT_SIZE: f32 = 24.0;
const HUD_LINE_HEIGHT: f32 = 30.0;

#[derive(Debug, Clone, Copy)]
pub struct UiState {
    pub panel_open: bool,
}

impl Default for UiState {
    fn default() -> Self {
        Self { panel_open: true }
    }
}

pub fn draw_panel(
    d: &mut impl RaylibDrawGui,
    ui_state: &mut UiState,
    sim_params: &mut SimParams,
    _render_params: &mut RenderParams,
) {
    if !ui_state.panel_open {
        return;
    }

    d.gui_panel(Rectangle::new(12.0, 12.0, 460.0, 124.0), Some("Parameters"));

    let magnetic_field_value = format!("{:.2}", sim_params.magnetic_field);
    d.gui_slider(
        Rectangle::new(48.0, 76.0, 340.0, 28.0),
        "magnetic_field",
        magnetic_field_value,
        &mut sim_params.magnetic_field,
        0.0,
        8.0,
    );
}

pub fn draw_hud(
    d: &mut RaylibDrawHandle<'_>,
    sim: &Sim,
    sim_params: &SimParams,
    paused: bool,
    font: Option<&Font>,
) {
    let status = if paused { "paused" } else { "running" };
    let status_line = format!(
        "FPS: {}  B: {:.2}  t: {:.2}s  {}",
        d.get_fps(),
        sim_params.magnetic_field,
        sim.elapsed(),
        status
    );
    let diagnostics_line = format!(
        "screen: {}x{}  render: {}x{}  dpi: {:.2}x{:.2}",
        d.get_screen_width(),
        d.get_screen_height(),
        d.get_render_width(),
        d.get_render_height(),
        d.get_window_scale_dpi().x,
        d.get_window_scale_dpi().y
    );

    d.draw_rectangle(10, 150, 760, 72, Color::new(248, 248, 248, 230));
    d.draw_rectangle_lines(10, 150, 760, 72, Color::new(40, 40, 40, 180));
    draw_text_line(d, font, &status_line, Vector2::new(18.0, 158.0));
    draw_text_line(
        d,
        font,
        &diagnostics_line,
        Vector2::new(18.0, 158.0 + HUD_LINE_HEIGHT),
    );
}

fn draw_text_line(
    d: &mut RaylibDrawHandle<'_>,
    font: Option<&Font>,
    text: &str,
    position: Vector2,
) {
    if let Some(font) = font {
        d.draw_text_ex(font, text, position, HUD_FONT_SIZE, 1.0, Color::BLACK);
    } else {
        d.draw_text(
            text,
            position.x as i32,
            position.y as i32,
            HUD_FONT_SIZE as i32,
            Color::BLACK,
        );
    }
}
