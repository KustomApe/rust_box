// `shop` モジュール。サブモジュール cart は shop/cart.rs にある。
pub mod cart;

/// 税込価格（10%）
pub fn with_tax(price: u32) -> u32 {
    price * 110 / 100
}
