//! 第10章: モジュールとテスト
//!
//! 演習は `src/exercises.rs` に書きます。
//! `--features solution` を付けると `solutions/exercises.rs`（模範解答）が使われます。
//!
//! ちなみにこのファイル自体がモジュールの実例です:
//! `mod exercises;` は `src/exercises.rs` を読み込み、
//! `#[path = ...]` で読み込むファイルを差し替え、
//! `pub use exercises::*;` で中身をクレートの直下に「再公開」しています。

#[cfg(not(feature = "solution"))]
mod exercises;
#[cfg(feature = "solution")]
#[path = "../solutions/exercises.rs"]
mod exercises;

pub use exercises::*;
