use crate::{
    AppState,
    error::AppError,
    models::{CartLine, NewOrder, Order, OrderItem, Product},
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use std::collections::BTreeMap;

/// この金額以上で送料無料
pub const FREE_SHIPPING_THRESHOLD: i64 = 5000;
pub const SHIPPING_FEE: i64 = 500;

/// 送料計算。DB に依存しない純粋関数にしておくと単体テストしやすい。
pub fn calc_shipping(subtotal: i64) -> i64 {
    if subtotal >= FREE_SHIPPING_THRESHOLD { 0 } else { SHIPPING_FEE }
}

/// 入力チェックと、同じ商品が複数行あればまとめる処理。
fn validate(order: &NewOrder) -> Result<BTreeMap<i64, i64>, AppError> {
    if order.customer_name.trim().is_empty() {
        return Err(AppError::BadRequest("お名前を入力してください".into()));
    }
    let email = order.email.trim();
    if !email.contains('@') || email.starts_with('@') || email.ends_with('@') {
        return Err(AppError::BadRequest("メールアドレスの形式が正しくありません".into()));
    }
    if order.items.is_empty() {
        return Err(AppError::BadRequest("カートが空です".into()));
    }
    let mut merged = BTreeMap::new();
    for CartLine { product_id, quantity } in &order.items {
        if *quantity <= 0 {
            return Err(AppError::BadRequest("数量は 1 以上にしてください".into()));
        }
        *merged.entry(*product_id).or_insert(0) += quantity;
    }
    Ok(merged)
}

/// POST /api/orders — 注文確定。
///
/// 在庫確認・在庫引き当て・注文登録を 1 トランザクションで行うので、
/// 途中で失敗したら全部なかったことになる(在庫だけ減る、などが起きない)。
pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<NewOrder>,
) -> Result<(StatusCode, Json<Order>), AppError> {
    let lines = validate(&input)?;

    let mut tx = state.db.begin().await?;
    let mut priced = Vec::with_capacity(lines.len());
    let mut subtotal = 0i64;

    for (&product_id, &quantity) in &lines {
        let product = sqlx::query_as::<_, Product>(
            "SELECT id, name, description, price, stock, image FROM products WHERE id = ?",
        )
        .bind(product_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("商品 {product_id} は見つかりません")))?;

        // 「在庫が足りるときだけ減らす」を 1 文で行い、同時注文でもマイナスにならないようにする
        let updated = sqlx::query("UPDATE products SET stock = stock - ?1 WHERE id = ?2 AND stock >= ?1")
            .bind(quantity)
            .bind(product_id)
            .execute(&mut *tx)
            .await?;
        if updated.rows_affected() == 0 {
            return Err(AppError::Conflict(format!(
                "「{}」の在庫が足りません(残り {} 点)",
                product.name, product.stock
            )));
        }

        subtotal += product.price * quantity;
        priced.push((product, quantity));
    }

    let shipping = calc_shipping(subtotal);
    let total = subtotal + shipping;

    let order_id: i64 = sqlx::query_scalar(
        "INSERT INTO orders (customer_name, email, subtotal, shipping, total)
         VALUES (?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(input.customer_name.trim())
    .bind(input.email.trim())
    .bind(subtotal)
    .bind(shipping)
    .bind(total)
    .fetch_one(&mut *tx)
    .await?;

    for (product, quantity) in &priced {
        sqlx::query(
            "INSERT INTO order_items (order_id, product_id, quantity, unit_price) VALUES (?, ?, ?, ?)",
        )
        .bind(order_id)
        .bind(product.id)
        .bind(quantity)
        .bind(product.price)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    let order = fetch_order(&state, order_id).await?;
    Ok((StatusCode::CREATED, Json(order)))
}

/// GET /api/orders/{id}
pub async fn show(State(state): State<AppState>, Path(id): Path<i64>) -> Result<Json<Order>, AppError> {
    fetch_order(&state, id).await.map(Json)
}

async fn fetch_order(state: &AppState, id: i64) -> Result<Order, AppError> {
    let row: Option<(i64, String, String, i64, i64, i64, String)> = sqlx::query_as(
        "SELECT id, customer_name, email, subtotal, shipping, total, created_at FROM orders WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?;
    let (id, customer_name, email, subtotal, shipping, total, created_at) =
        row.ok_or_else(|| AppError::NotFound(format!("注文 {id} は見つかりません")))?;

    let items = sqlx::query_as::<_, OrderItem>(
        "SELECT oi.product_id, p.name, oi.quantity, oi.unit_price
         FROM order_items oi JOIN products p ON p.id = oi.product_id
         WHERE oi.order_id = ? ORDER BY oi.id",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;

    Ok(Order { id, customer_name, email, subtotal, shipping, total, created_at, items })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipping_is_free_at_threshold() {
        assert_eq!(calc_shipping(4999), SHIPPING_FEE);
        assert_eq!(calc_shipping(5000), 0);
    }

    #[test]
    fn validate_merges_duplicate_lines() {
        let order = NewOrder {
            customer_name: "フェリス".into(),
            email: "ferris@example.com".into(),
            items: vec![
                CartLine { product_id: 1, quantity: 2 },
                CartLine { product_id: 1, quantity: 3 },
            ],
        };
        let merged = validate(&order).unwrap();
        assert_eq!(merged.get(&1), Some(&5));
    }

    #[test]
    fn validate_rejects_bad_email_and_zero_quantity() {
        let mut order = NewOrder {
            customer_name: "a".into(),
            email: "no-at-mark".into(),
            items: vec![CartLine { product_id: 1, quantity: 1 }],
        };
        assert!(matches!(validate(&order), Err(AppError::BadRequest(_))));
        order.email = "a@b.c".into();
        order.items[0].quantity = 0;
        assert!(matches!(validate(&order), Err(AppError::BadRequest(_))));
    }
}
