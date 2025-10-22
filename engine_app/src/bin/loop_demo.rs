fn main() {
    engine_app::init_logging();
    let mut app = engine_ecs::App::new(60.0);
    let mut last = std::time::Instant::now();
    for _ in 0..3 { // tiny smoke
        let now = std::time::Instant::now();
        let dt = (now - last).as_secs_f32();
        last = now;
        app.run_frame(dt.max(0.0).min(0.05));
    }
    println!("ECS loop scaffold OK");
}
