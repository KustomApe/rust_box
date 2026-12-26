//! 第13章: 総合プロジェクト（CLI ツール）
//!
//! 演習は `src/exercises.rs` に書きます。
//! `--features solution` を付けると `solutions/exercises.rs`（模範解答）が使われます。

#[cfg(not(feature = "solution"))]
mod exercises;
#[cfg(feature = "solution")]
#[path = "../solutions/exercises.rs"]
mod exercises;

pub use exercises::*;

/// CLI の使い方（main.rs から表示する）
pub const USAGE: &str = "\
使い方:
  ch13_project count  <ファイル>                 単語の出現回数トップ10
  ch13_project stats  <ファイル>                 行数・単語数・文字数
  ch13_project search <検索語> <ファイル> [-i]   検索語を含む行（-i で大文字小文字を無視）
  ch13_project todo list <ファイル>              ToDo 一覧
  ch13_project todo add  <ファイル> <内容...>    ToDo を追加
  ch13_project todo done <ファイル> <番号>       ToDo を完了にする";
