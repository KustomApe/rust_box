//! ミニ EC サイト「Rusty Shop」のライブラリ部分。
//! `main.rs` からも統合テストからも `app()` を呼べるように lib に分けている。

pub mod error;
pub mod models;
pub mod routes;

use axum::Router;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use std::str::FromStr;
use tower_http::{services::ServeDir, trace::TraceLayer};

/// ハンドラ間で共有する状態。`Clone` は中身(コネクションプール)の参照カウントを増やすだけ。
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
}

/// DB に接続し、マイグレーション(テーブル作成 + 初期商品)を流す。
pub async fn init_db(url: &str) -> Result<SqlitePool, sqlx::Error> {
    let opts = SqliteConnectOptions::from_str(url)?
        .create_if_missing(true)
        .foreign_keys(true);
    // `:memory:` は接続ごとに別 DB になるので、テストでは接続数を 1 に絞る
    let max = if url.contains(":memory:") { 1 } else { 5 };
    let pool = SqlitePoolOptions::new().max_connections(max).connect_with(opts).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// ルーティング全体を組み立てる。
pub fn app(db: SqlitePool) -> Router {
    let static_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/static");
    Router::new()
        .nest("/api", routes::api_router())
        .fallback_service(ServeDir::new(static_dir))
        .layer(TraceLayer::new_for_http())
        .with_state(AppState { db })
}
