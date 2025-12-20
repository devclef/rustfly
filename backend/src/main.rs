use firefly_reporting_backend::{create_app, TlsConfig};
use std::net::SocketAddr;
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize structured logging with correlation IDs
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(false)
                .with_thread_ids(true)
                .with_thread_names(true)
        )
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info"))
        )
        .init();

    // Create the application with all routes and middleware
    let app = create_app().await?;

    // Configure server
    let tls_config = TlsConfig::from_env();
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));

    if tls_config.should_use_tls() {
        warn!("TLS configuration detected but not fully implemented in this version");
        warn!("For production deployment, use a reverse proxy (nginx/traefik) for TLS termination");
    }

    info!("Starting HTTP server on {} (use reverse proxy for HTTPS in production)", addr);

    // Start HTTP server
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await?;

    Ok(())
}
