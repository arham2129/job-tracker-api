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
    let page = format!(
        "/applications?status=interview&after_id={}",
        created["id"].as_i64().unwrap() - 1
    );
    assert!(send(&app, "GET", &page, "").await.1.contains("Acme"));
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

#[tokio::test]
async fn pages_are_bounded_and_filter_before_limiting() {
    let app = setup().await;
    for query in ["limit=0", "limit=101", "after_id=-1", "limit=abc"] {
        let uri = format!("/applications?{query}");
        assert_eq!(send(&app, "GET", &uri, "").await.0, 400);
    }

    let mut ids = Vec::new();
    for status in ["offer", "rejected", "offer", "offer"] {
        let input = serde_json::json!({"company":"Page test","role":"Dev","status":status});
        let (code, body) = send(&app, "POST", "/applications", &input.to_string()).await;
        assert_eq!(code, 201);
        ids.push(
            serde_json::from_str::<serde_json::Value>(&body).unwrap()["id"]
                .as_i64()
                .unwrap(),
        );
    }
    let mut after = ids[0] - 1;
    for expected in [ids[0], ids[2], ids[3]] {
        let uri = format!("/applications?status=offer&limit=1&after_id={after}");
        let (code, body) = send(&app, "GET", &uri, "").await;
        assert_eq!(code, 200);
        let rows: Vec<serde_json::Value> = serde_json::from_str(&body).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["id"], expected);
        after = expected;
    }
    for id in ids {
        let uri = format!("/applications/{id}");
        assert_eq!(send(&app, "DELETE", &uri, "").await.0, 204);
    }
}

#[tokio::test]
async fn default_page_continues_after_the_last_returned_id() {
    let app = setup().await;
    let mut ids = Vec::new();
    for _ in 0..51 {
        let (code, body) = send(
            &app,
            "POST",
            "/applications",
            r#"{"company":"Boundary","role":"Dev","status":"applied"}"#,
        )
        .await;
        assert_eq!(code, 201);
        ids.push(
            serde_json::from_str::<serde_json::Value>(&body).unwrap()["id"]
                .as_i64()
                .unwrap(),
        );
    }
    let mut cursor = ids[0] - 1;
    let mut found = Vec::new();
    while cursor < ids[50] {
        let uri = format!("/applications?status=applied&after_id={cursor}");
        let (code, body) = send(&app, "GET", &uri, "").await;
        assert_eq!(code, 200);
        let rows: Vec<serde_json::Value> = serde_json::from_str(&body).unwrap();
        if found.is_empty() {
            assert_eq!(rows.len(), 50);
        }
        assert!(!rows.is_empty() && rows.len() <= 50);
        for row in rows {
            let id = row["id"].as_i64().unwrap();
            assert!(id > cursor);
            if ids.contains(&id) {
                found.push(id);
            }
            cursor = id;
        }
    }
    for id in &ids {
        assert_eq!(
            send(&app, "DELETE", &format!("/applications/{id}"), "")
                .await
                .0,
            204
        );
    }
    assert_eq!(found, ids);
}
