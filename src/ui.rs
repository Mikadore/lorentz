use crate::render::RenderParams;
use crate::sim::{Sim, SimParams};
use raylib::prelude::*;
use raylib::rgui::RaylibDrawGui;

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

    d.gui_panel(Rectangle::new(12.0, 12.0, 324.0, 96.0), Some("Parameters"));

    let magnetic_field_value = format!("{:.2}", sim_params.magnetic_field);
    d.gui_slider(
        Rectangle::new(32.0, 58.0, 248.0, 20.0),
        "magnetic_field",
        magnetic_field_value,
        &mut sim_params.magnetic_field,
        0.0,
        8.0,
    );
}

pub fn draw_hud(d: &mut RaylibDrawHandle<'_>, sim: &Sim, sim_params: &SimParams, paused: bool) {
    let status = if paused { "paused" } else { "running" };
    let hud = format!(
        "FPS: {}  B: {:.2}  t: {:.2}s  {}",
        d.get_fps(),
        sim_params.magnetic_field,
        sim.elapsed(),
        status
    );

    d.draw_text(&hud, 16, 124, 18, Color::DARKGRAY);
}
