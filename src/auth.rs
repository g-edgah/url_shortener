use axum::{extract::{Request, State}, http::StatusCode, middleware::Next, response::IntoResponse};
use sha3::{Digest, Sha3_256};
use sqlx::PgPool;
use metrics::counter;
use subtle::ConstantTimeEq; //to prevent leaks by compairing time

use crate::utils::internal_error;

#[derive(serde::Serialize)]
struct Setting {
    #[allow(dead_code)]
    id: String,
    encrypted_global_api_key: String,
}

pub async fn auth (
    State(pool): State<PgPool>,
    req: Request,
    next: Next,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    
    let labels = [("uri", format!("{}", req.uri()))];

    let api_key = req
        .headers()
        .get("x-api-key")
        .map(|value| value.to_str().unwrap_or_default())
        .ok_or_else(|| {
            tracing::error!("unauthorized api call: no api key provided");
            counter!("unauthenticated_calls_count", &labels).increment(1);

            (StatusCode::UNAUTHORIZED, "Unauthorized".into())
        })?;

        let fetch_setting_timeout = tokio::time::Duration::from_millis(300);

        let setting = tokio::time::timeout(
            fetch_setting_timeout,
            sqlx::query_as!(
                Setting,
                "select id, encrypted_global_api_key from settings where id = $1",
                "DEFAULT_SETTINGS"
            )
            .fetch_one(&pool)
        )
        .await
        .map_err(internal_error)?
        .map_err(internal_error)?;

        let mut hasher = Sha3_256::new();
        hasher.update(api_key.as_bytes());
        let provided_api_key = hasher.finalize();

        let provided_hex = hex::encode(&provided_api_key);

        let expected_key = setting.encrypted_global_api_key.as_bytes();
        let  provided_key = provided_hex.as_bytes();


        if !bool::from(provided_key.ct_eq(expected_key)) {

            //println!("provided=|{}| stored=|{}|", hex::encode(&provided_api_key), setting.encrypted_global_api_key);

            tracing::error!("Unauthenticated call to api: incorrect key provided");

            counter!("unauthenticated_calls_count", &labels).increment(1);

            return Err((StatusCode::UNAUTHORIZED, "Unauthorized".into()));
        }

        Ok(next.run(req).await)
    
}