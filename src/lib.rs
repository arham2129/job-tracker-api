mod error;
mod handlers;
mod models;

use axum::{http::header::CONTENT_TYPE, response::Html, routing::get, Router};
use sqlx::PgPool;

/// Builds the router. Kept apart from `main` so tests can call it directly.
pub fn app(pool: PgPool) -> Router {
    Router::new()
        .route(
            "/",
            get(|| async { Html(include_str!("../static/index.html")) }),
        )
        .route(
            "/desk.svg",
            get(|| async {
                (
                    [(CONTENT_TYPE, "image/svg+xml")],
                    include_str!("../static/desk.svg"),
                )
            }),
        )
        .route(
            "/font.woff2",
            get(|| async {
                (
                    [(CONTENT_TYPE, "font/woff2")],
                    include_bytes!("../static/font.woff2"),
                )
            }),
        )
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
