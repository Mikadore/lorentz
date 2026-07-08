use crate::sim::RenderState;
use raylib::prelude::*;

#[derive(Debug, Clone, Copy)]
pub struct RenderParams {
    pub show_grid: bool,
    pub show_axes: bool,
    pub cube_size: f32,
}

impl Default for RenderParams {
    fn default() -> Self {
        Self {
            show_grid: true,
            show_axes: true,
            cube_size: 1.0,
        }
    }
}

pub fn draw_scene(
    d: &mut RaylibDrawHandle<'_>,
    camera: Camera3D,
    params: &RenderParams,
    state: &RenderState<'_>,
) {
    let cylinder = state.cylinder();

    d.draw_mode3D(camera, |mut d3| {
        if params.show_grid {
            d3.draw_grid(20, 1.0);
        }

        if params.show_axes {
            draw_axes(&mut d3);
        }

        d3.draw_cube(
            Vector3::ZERO,
            params.cube_size,
            params.cube_size,
            params.cube_size,
            Color::SKYBLUE,
        );
        d3.draw_cube_wires(
            Vector3::ZERO,
            params.cube_size,
            params.cube_size,
            params.cube_size,
            Color::BLUE,
        );
        d3.draw_cylinder_ex(
            to_raylib_vec3(cylinder.0),
            to_raylib_vec3(cylinder.1),
            0.25,
            0.25,
            24,
            Color::ORANGE,
        );
    });
}

fn to_raylib_vec3(value: glam::Vec3) -> Vector3 {
    Vector3::new(value.x, value.y, value.z)
}

fn draw_axes(d: &mut impl RaylibDraw3D) {
    let axis_length = 3.0;

    d.draw_line3D(
        Vector3::new(-axis_length, 0.0, 0.0),
        Vector3::new(axis_length, 0.0, 0.0),
        Color::RED,
    );
    d.draw_line3D(
        Vector3::new(0.0, -axis_length, 0.0),
        Vector3::new(0.0, axis_length, 0.0),
        Color::GREEN,
    );
    d.draw_line3D(
        Vector3::new(0.0, 0.0, -axis_length),
        Vector3::new(0.0, 0.0, axis_length),
        Color::BLUE,
    );
}
