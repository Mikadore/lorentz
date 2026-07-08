use crate::physics;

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
}

impl Sim {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    pub fn step(&mut self, params: &SimParams, dt: f32) {
        let _field = physics::magnetic_field_vector(params.magnetic_field);
        self.elapsed += dt;
    }
}
