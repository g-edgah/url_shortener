mod routes;

use axum::Router;
use std::error::Error;
use tracing_subscriber::layer::SubscriberInitExt;
use tracing_subscriber::util::SubscriberInitExt;
use crate::routes::health;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "url_shortener=debug".into())
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let app = Router::new()
        .route("/health", get(health));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Could not convert listener address to local address");

    tracing::debug!(
        "listening on {}",
        listener
        .local_addr()
        .expect("Could not convert listener address to local address")
    );

    axum::serve(listener, app)
        .await
        .expect("could not fully create server")

    Ok(())
}
