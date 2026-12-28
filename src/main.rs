mod routes;
mod utils;
mod auth;


use axum::{Router, middleware};
use axum::routing::{get, post, patch};
use axum_prometheus::PrometheusMetricLayer;
use dotenvy::dotenv;
use sqlx::postgres::PgPoolOptions;
use tower_http::trace::TraceLayer;
use std::error::Error;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use crate::routes::{health, redirect, create_link, update_link, get_link_statistics};
use crate::auth::auth;


#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {

    // importing env variables
    dotenv().ok();

    
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "url_shortener=debug".into())
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let (prometheus_layer, metric_handle) = PrometheusMetricLayer::pair();
     

    // database
    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL is a required environment variable");

    let db = PgPoolOptions::new()
        .max_connections(20)
        .connect(&db_url)
        .await?;


    let app = Router::new()
        .route("/create", post(create_link))
        .route("/statistics/{id}", get(get_link_statistics))
        .route_layer(middleware::from_fn_with_state(db.clone(), auth))
        .route( 
            "/{id}", 
                patch(update_link)
                .route_layer(middleware::from_fn_with_state(db.clone(), auth))
                .get(redirect)
        )
        .route("/metrics", get(|| async move {metric_handle.render()})) 
        .route("/health", get(health))
        .layer(TraceLayer::new_for_http())
        .layer(prometheus_layer)
        .with_state(db);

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
        .expect("could not fully create server");

    Ok(())
}
