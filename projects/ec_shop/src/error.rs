use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

/// アプリ全体のエラー型。ハンドラは `Result<T, AppError>` を返せば
/// `IntoResponse` 実装により自動で JSON エラーレスポンスになる。
#[derive(Debug)]
pub enum AppError {
    NotFound(String),
    BadRequest(String),
    /// 在庫不足など、リクエストは正しいが今は処理できないもの
    Conflict(String),
    Db(sqlx::Error),
}

// `?` で sqlx::Error を AppError に変換できるようにする
impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::Db(e)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            AppError::NotFound(m) => (StatusCode::NOT_FOUND, m),
            AppError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            AppError::Conflict(m) => (StatusCode::CONFLICT, m),
            AppError::Db(e) => {
                tracing::error!("database error: {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, "内部エラーが発生しました".to_string())
            }
        };
        (status, Json(json!({ "error": msg }))).into_response()
    }
}
