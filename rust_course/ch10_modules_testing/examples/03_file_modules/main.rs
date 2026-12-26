// 実行: cargo run -p ch10_modules_testing --example 03_file_modules
//
// モジュールをファイルに分割する例。ディレクトリ構成:
//
//   03_file_modules/
//   ├── main.rs        ← ここ（クレートのルート）
//   ├── greet.rs       ← mod greet;
//   ├── shop.rs        ← mod shop;   （shop のルート）
//   └── shop/
//       └── cart.rs    ← shop.rs の中の pub mod cart;

mod greet; // greet.rs を読み込む
mod shop; // shop.rs を読み込む

use shop::cart::Cart;

fn main() {
    greet::hello("Ferris");

    let mut cart = Cart::new();
    cart.add("りんご", 120);
    cart.add("みかん", 80);
    println!("合計: {}円（税込 {}円）", cart.total(), shop::with_tax(cart.total()));
}
