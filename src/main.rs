mod app;
mod physics;
mod render;
mod sim;
mod ui;

use app::App;
use color_eyre::eyre::Result;
use tracing::info;

fn main() -> Result<()> {
    color_eyre::install()?;
    init_tracing();

    info!("starting Particle Chamber");

    let (mut rl, thread) = raylib::init()
        .size(1280, 720)
        .title("Particle Chamber")
        .build();
    rl.set_target_fps(60);

    let mut app = App::new();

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
