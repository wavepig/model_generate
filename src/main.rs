#[tokio::main]
async fn main() {
    let default_log_directive = format!("{}=DEBUG", env!("CARGO_PKG_NAME"));
    let rust_log = std::env::var("RUST_LOG").unwrap_or(default_log_directive);
    println!("RUST_LOG: {:?}", rust_log);

    tracing_subscriber::fmt()
        .without_time()
        .with_env_filter(rust_log)
        .init();

    hologram_trellis_model::run().await;
}
