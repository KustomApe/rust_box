mod orders;
mod products;

use crate::AppState;
use axum::{Router, routing::get};

pub use orders::{FREE_SHIPPING_THRESHOLD, SHIPPING_FEE, calc_shipping};

pub fn api_router() -> Router<AppState> {
    Router::new()
        .route("/products", get(products::list))
        .route("/products/{id}", get(products::show))
        .route("/orders", axum::routing::post(orders::create))
        .route("/orders/{id}", get(orders::show))
}
