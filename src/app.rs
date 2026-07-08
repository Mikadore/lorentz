use crate::render::{self, RenderParams};
use crate::sim::{Sim, SimParams};
use crate::ui::{self, UiState};
use raylib::prelude::*;
use tracing::info;

pub struct App {
    sim: Sim,
    sim_params: SimParams,
    render_params: RenderParams,
    ui_state: UiState,
    ui_font: Option<Font>,
    camera: Camera3D,
    paused: bool,
}

impl App {
    pub fn new(ui_font: Option<Font>) -> Self {
        let camera =
            Camera3D::perspective(Vector3::new(6.0, 5.0, 6.0), Vector3::ZERO, Vector3::Y, 45.0);

        Self {
            sim: Sim::new(),
            sim_params: SimParams::default(),
            render_params: RenderParams::default(),
            ui_state: UiState::default(),
            ui_font,
            camera,
            paused: false,
        }
    }

    pub fn handle_hotkeys(&mut self, rl: &RaylibHandle) {
        if rl.is_key_pressed(KeyboardKey::KEY_R) {
            info!("reset requested");
        }

        if rl.is_key_pressed(KeyboardKey::KEY_SPACE) {
            self.paused = !self.paused;
            info!(paused = self.paused, "pause toggled");
        }
    }

    pub fn update(&mut self, dt: f32) {
        if !self.paused {
            self.sim.step(&self.sim_params, dt);
        }
    }

    pub fn draw(&mut self, d: &mut RaylibDrawHandle<'_>) {
        d.clear_background(Color::RAYWHITE);

        let render_state = self.sim.render_state();
        render::draw_scene(d, self.camera, &self.render_params, &render_state);
        ui::draw_panel(
            d,
            &mut self.ui_state,
            &mut self.sim_params,
            &mut self.render_params,
        );
        ui::draw_hud(
            d,
            &self.sim,
            &self.sim_params,
            self.paused,
            self.ui_font.as_ref(),
        );
    }
}
