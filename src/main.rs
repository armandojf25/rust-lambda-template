use rust_lambda_template::state::AppState;
use rust_lambda_template::routes;

#[tokio::main]
async fn main() -> Result<(), lambda_http::Error> {
    init_tracing();

    let state = AppState::new();
    let app = routes::app(state);

    if is_lambda() {
        tracing::info!("starting in lambda mode");
        lambda_http::run(app).await
    } else {
        let port = std::env::var("PORT").unwrap_or_else(|_| "3000".into());
        let addr = format!("0.0.0.0:{port}");
        tracing::info!(%addr, "starting local server");

        let listener = tokio::net::TcpListener::bind(&addr).await?;
        axum::serve(listener, app).await?;
        Ok(())
    }
}

/// AWS Lambda sets this when running inside the runtime.
/// If that var exists we know we're on Lambda -- no cfg flags needed.
fn is_lambda() -> bool {
    std::env::var("AWS_LAMBDA_RUNTIME_API").is_ok()
}

fn init_tracing() {
    use tracing_subscriber::EnvFilter;

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    if is_lambda() {
        // JSON for CloudWatch
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .json()
            .with_target(false)
            .init();
    } else {
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .init();
    }
}
