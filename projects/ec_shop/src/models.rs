use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub description: String,
    /// 税込価格(円)
    pub price: i64,
    pub stock: i64,
    pub image: String,
}

/// カート内の 1 行。カート自体はブラウザ(localStorage)に持たせ、
/// 注文確定時にまとめてサーバーへ送る。
#[derive(Debug, Clone, Deserialize)]
pub struct CartLine {
    pub product_id: i64,
    pub quantity: i64,
}

#[derive(Debug, Deserialize)]
pub struct NewOrder {
    pub customer_name: String,
    pub email: String,
    pub items: Vec<CartLine>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct OrderItem {
    pub product_id: i64,
    pub name: String,
    pub quantity: i64,
    pub unit_price: i64,
}

#[derive(Debug, Serialize)]
pub struct Order {
    pub id: i64,
    pub customer_name: String,
    pub email: String,
    pub subtotal: i64,
    pub shipping: i64,
    pub total: i64,
    pub created_at: String,
    pub items: Vec<OrderItem>,
}
