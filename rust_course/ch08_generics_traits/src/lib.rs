//! 第8章: ジェネリクス・トレイト・ライフタイム
//!
//! 演習は `src/exercises.rs` に書きます。
//! `--features solution` を付けると `solutions/exercises.rs`（模範解答）が使われます。

#[cfg(not(feature = "solution"))]
mod exercises;
#[cfg(feature = "solution")]
#[path = "../solutions/exercises.rs"]
mod exercises;

pub use exercises::*;
