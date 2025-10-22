pub fn init_logging() {
    let _ = tracing_subscriber::fmt::try_init();
}
