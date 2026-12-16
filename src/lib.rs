mod error;
mod handlers;
mod models;

use axum::{routing::get, Router};
use sqlx::PgPool;

/// Builds the router. Kept apart from `main` so tests can call it directly.
pub fn app(pool: PgPool) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/applications", get(handlers::list).post(handlers::create))
        .route(
            "/applications/{id}",
            get(handlers::find)
                .put(handlers::update)
                .delete(handlers::remove),
        )
        .with_state(pool)
}
