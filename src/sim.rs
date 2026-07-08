use crate::physics;
use glam::Vec3;
use std::marker::PhantomData;

#[derive(Debug, Clone, Copy)]
pub struct SimParams {
    pub magnetic_field: f32,
}

impl Default for SimParams {
    fn default() -> Self {
        Self {
            magnetic_field: 2.0,
        }
    }
}

#[derive(Debug, Default)]
pub struct Sim {
    elapsed: f32,
    cylinder_start: Vec3,
    cylinder_end: Vec3,
}

#[derive(Debug, Clone, Copy)]
pub struct RenderState<'a> {
    cylinder_start: Vec3,
    cylinder_end: Vec3,
    _sim: PhantomData<&'a Sim>,
}

impl RenderState<'_> {
    pub fn cylinder(&self) -> (Vec3, Vec3) {
        (self.cylinder_start, self.cylinder_end)
    }
}

impl Sim {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    pub fn render_state(&self) -> RenderState<'_> {
        RenderState {
            cylinder_start: self.cylinder_start,
            cylinder_end: self.cylinder_end,
            _sim: PhantomData,
        }
    }

    pub fn step(&mut self, params: &SimParams, dt: f32) {
        let _field = physics::magnetic_field_vector(params.magnetic_field);
        self.elapsed += dt;

        self.cylinder_start = Vec3::new(self.elapsed.cos() * 1.5, -1.0, self.elapsed.sin() * 1.5);
        self.cylinder_end = Vec3::new(-self.elapsed.cos() * 1.5, 1.0, -self.elapsed.sin() * 1.5);
    }
}
