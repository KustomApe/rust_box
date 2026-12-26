use crate::{AppState, error::AppError, models::Product};
use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ListParams {
    /// 商品名・説明の部分一致検索
    pub q: Option<String>,
}

/// GET /api/products?q=マグ
pub async fn list(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> Result<Json<Vec<Product>>, AppError> {
    let pattern = format!("%{}%", params.q.unwrap_or_default().trim());
    let products = sqlx::query_as::<_, Product>(
        "SELECT id, name, description, price, stock, image FROM products
         WHERE name LIKE ?1 OR description LIKE ?1
         ORDER BY id",
    )
    .bind(pattern)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(products))
}

/// GET /api/products/{id}
pub async fn show(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Product>, AppError> {
    sqlx::query_as::<_, Product>(
        "SELECT id, name, description, price, stock, image FROM products WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .map(Json)
    .ok_or_else(|| AppError::NotFound(format!("商品 {id} は見つかりません")))
}
