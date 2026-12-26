//! HTTP サーバーを立てずに、Router に直接リクエストを投げて API を検証する。

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt; // oneshot

async fn test_app() -> Router {
    let pool = ec_shop::init_db("sqlite::memory:").await.unwrap();
    ec_shop::app(pool)
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

fn get(uri: &str) -> Request<Body> {
    Request::get(uri).body(Body::empty()).unwrap()
}

fn post_json(uri: &str, body: Value) -> Request<Body> {
    Request::post(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

#[tokio::test]
async fn lists_and_searches_products() {
    let app = test_app().await;
    let (status, body) = send(&app, get("/api/products")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().unwrap().len(), 6);

    let (_, body) = send(&app, get("/api/products?q=%E3%83%9E%E3%82%B0")).await; // "マグ"
    let names: Vec<_> = body.as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["所有権マグカップ"]);
}

#[tokio::test]
async fn unknown_product_is_404() {
    let app = test_app().await;
    let (status, body) = send(&app, get("/api/products/999")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body["error"].is_string());
}

#[tokio::test]
async fn places_order_and_reduces_stock() {
    let app = test_app().await;
    let order = json!({
        "customer_name": "フェリス",
        "email": "ferris@example.com",
        "items": [{ "product_id": 1, "quantity": 2 }, { "product_id": 3, "quantity": 1 }]
    });
    let (status, body) = send(&app, post_json("/api/orders", order)).await;
    assert_eq!(status, StatusCode::CREATED);
    // 3200*2 + 400 = 6800 → 送料無料
    assert_eq!(body["subtotal"], 6800);
    assert_eq!(body["shipping"], 0);
    assert_eq!(body["total"], 6800);
    assert_eq!(body["items"].as_array().unwrap().len(), 2);

    let (_, product) = send(&app, get("/api/products/1")).await;
    assert_eq!(product["stock"], 18);

    let id = body["id"].as_i64().unwrap();
    let (status, fetched) = send(&app, get(&format!("/api/orders/{id}"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched["total"], 6800);
}

#[tokio::test]
async fn small_order_pays_shipping() {
    let app = test_app().await;
    let order = json!({
        "customer_name": "a", "email": "a@b.c",
        "items": [{ "product_id": 3, "quantity": 1 }]
    });
    let (_, body) = send(&app, post_json("/api/orders", order)).await;
    assert_eq!(body["shipping"], 500);
    assert_eq!(body["total"], 900);
}

#[tokio::test]
async fn out_of_stock_rolls_back_whole_order() {
    let app = test_app().await;
    // 商品1は在庫あり、商品5(在庫5)は不足 → 全体が失敗し、商品1の在庫も減らない
    let order = json!({
        "customer_name": "a", "email": "a@b.c",
        "items": [{ "product_id": 1, "quantity": 1 }, { "product_id": 5, "quantity": 6 }]
    });
    let (status, _) = send(&app, post_json("/api/orders", order)).await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (_, product) = send(&app, get("/api/products/1")).await;
    assert_eq!(product["stock"], 20);
}

#[tokio::test]
async fn rejects_empty_cart() {
    let app = test_app().await;
    let order = json!({ "customer_name": "a", "email": "a@b.c", "items": [] });
    let (status, _) = send(&app, post_json("/api/orders", order)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
