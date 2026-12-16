use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use sqlx::PgPool;

use crate::{
    error::ApiError,
    models::{Application, Filter, NewApplication},
};

pub async fn create(
    State(pool): State<PgPool>,
    Json(input): Json<NewApplication>,
) -> Result<(StatusCode, Json<Application>), ApiError> {
    let (company, role, status) = input.validate()?;
    let row = sqlx::query_as(
        "INSERT INTO applications (company, role, status) VALUES ($1, $2, $3) RETURNING *",
    )
    .bind(company)
    .bind(role)
    .bind(status)
    .fetch_one(&pool)
    .await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn list(
    State(pool): State<PgPool>,
    Query(filter): Query<Filter>,
) -> Result<Json<Vec<Application>>, ApiError> {
    let rows = sqlx::query_as(
        "SELECT * FROM applications WHERE ($1::text IS NULL OR status = $1) ORDER BY id",
    )
    .bind(filter.status)
    .fetch_all(&pool)
    .await?;
    Ok(Json(rows))
}

pub async fn find(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<Application>, ApiError> {
    let row = sqlx::query_as("SELECT * FROM applications WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await?;
    Ok(Json(row))
}

pub async fn update(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(input): Json<NewApplication>,
) -> Result<Json<Application>, ApiError> {
    let (company, role, status) = input.validate()?;
    let row = sqlx::query_as(
        "UPDATE applications SET company = $1, role = $2, status = $3 WHERE id = $4 RETURNING *",
    )
    .bind(company)
    .bind(role)
    .bind(status)
    .bind(id)
    .fetch_one(&pool)
    .await?;
    Ok(Json(row))
}

pub async fn remove(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let result = sqlx::query("DELETE FROM applications WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
