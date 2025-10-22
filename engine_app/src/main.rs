fn main() {
    engine_app::init_logging();
    let ver = ape::World::version();
    println!("APE version: {}.{}.{}", ver.0, ver.1, ver.2);
    let _w = ape::World::new().expect("world");
    println!("Created APE world OK");
}
