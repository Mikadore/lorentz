use glam::Vec3;

/// Physics helpers stay independent from Raylib so simulation code can grow separately.
pub fn magnetic_field_vector(strength: f32) -> Vec3 {
    Vec3::Y * strength
}
