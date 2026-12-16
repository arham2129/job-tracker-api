use axum::{body::Body, http::Request, Router};
use tower::ServiceExt;

async fn setup() -> Router {
    dotenvy::dotenv().ok();
    let url = std::env::var("DATABASE_URL").expect("set DATABASE_URL");
    let pool = sqlx::PgPool::connect(&url).await.unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    job_tracker_api::app(pool)
}

async fn send(app: &Router, method: &str, uri: &str, body: &str) -> (u16, String) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = axum::body::to_bytes(response.into_body(), 1_000_000)
        .await
        .unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::test]
async fn create_read_update_delete() {
    let app = setup().await;
    let (status, body) = send(
        &app,
        "POST",
        "/applications",
        r#"{"company":"Acme","role":"Dev"}"#,
    )
    .await;
    assert_eq!(status, 201);
    let created: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(created["status"], "applied");
    let uri = format!("/applications/{}", created["id"]);

    assert_eq!(send(&app, "GET", &uri, "").await.0, 200);
    let update = r#"{"company":"Acme","role":"Dev","status":"interview"}"#;
    assert!(send(&app, "PUT", &uri, update)
        .await
        .1
        .contains("interview"));
    assert!(send(&app, "GET", "/applications?status=interview", "")
        .await
        .1
        .contains("Acme"));
    assert_eq!(send(&app, "DELETE", &uri, "").await.0, 204);
    assert_eq!(send(&app, "GET", &uri, "").await.0, 404);
    assert_eq!(send(&app, "DELETE", &uri, "").await.0, 404);
}

#[tokio::test]
async fn rejects_invalid_input() {
    let app = setup().await;
    let blank = r#"{"company":" ","role":"Dev"}"#;
    assert_eq!(send(&app, "POST", "/applications", blank).await.0, 400);
    let bad = r#"{"company":"Acme","role":"Dev","status":"ghosted"}"#;
    assert_eq!(send(&app, "POST", "/applications", bad).await.0, 400);
}

#[tokio::test]
async fn serves_the_web_page() {
    let app = setup().await;
    let (status, body) = send(&app, "GET", "/", "").await;
    assert_eq!(status, 200);
    assert!(body.contains("Job Tracker"));
}
