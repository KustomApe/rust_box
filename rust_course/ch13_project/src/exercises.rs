// 第13章 演習（総合プロジェクト）
// README の Step1 〜 Step5 の順に `todo!()` を埋めていこう。
// テスト: `../scripts/check.sh 13`、動作確認: `cargo run -p ch13_project -- stats ch13_project/poem.txt`
#![allow(unused_variables, dead_code, unused_imports)]

use std::error::Error;
use std::fs;
use std::path::Path;

// ───────────────────────── Step 1: 引数の解析 ─────────────────────────

/// CLI のサブコマンド
#[derive(Debug, PartialEq)]
pub enum Command {
    Count { path: String },
    Stats { path: String },
    Search { query: String, path: String, ignore_case: bool },
    TodoList { path: String },
    TodoAdd { path: String, text: String },
    TodoDone { path: String, id: usize },
}

/// 演習13-1: コマンドライン引数（プログラム名を除く）を Command に変換する。
///
/// - `count <file>`
/// - `stats <file>`
/// - `search <query> <file> [-i | --ignore-case]`
/// - `todo list <file>`
/// - `todo add <file> <text...>`   （text は残りの引数をスペースで連結）
/// - `todo done <file> <id>`       （id は 1 以上の整数）
///
/// 引数が足りない・多すぎる・未知のコマンド・id が数値でない場合は Err(説明文)。
/// ヒント: スライスパターン `match args { [cmd, path] if cmd == "count" => ..., _ => ... }`
///         `&str` で比較したいなら `let v: Vec<&str> = args.iter().map(|s| s.as_str()).collect();`
pub fn parse_args(args: &[String]) -> Result<Command, String> {
    todo!()
}

// ───────────────────────── Step 2: 検索（minigrep） ─────────────────────────

/// 演習13-2: query を含む行を、元の順番で返す。
/// 戻り値の &str は contents の一部を指すので、ライフタイム 'a で結びつける。
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    todo!()
}

/// 演習13-3: 大文字・小文字を区別せずに検索する。
/// ヒント: `to_lowercase()`
pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    todo!()
}

// ───────────────────────── Step 3: テキスト統計 ─────────────────────────

#[derive(Debug, PartialEq)]
pub struct Stats {
    pub lines: usize,
    pub words: usize,
    pub chars: usize,
}

/// 演習13-4: 行数（`lines()`）、単語数（空白区切り）、文字数（`chars()`、改行も含む）を数える。
pub fn stats(contents: &str) -> Stats {
    todo!()
}

/// 演習13-5: 単語の出現回数を数え、多い順に top 件返す。
/// - 英数字以外の文字（空白・記号）で区切る。空の単語は無視
/// - 小文字にそろえて数える（"Rust" と "rust" は同じ）
/// - 回数が同じなら単語の辞書順
/// ヒント: HashMap<String, usize> と `entry(...).or_insert(0)`、`sort_by`
pub fn word_frequencies(contents: &str, top: usize) -> Vec<(String, usize)> {
    todo!()
}

// ───────────────────────── Step 4: ToDo 管理 ─────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct Todo {
    pub text: String,
    pub done: bool,
}

/// ファイル形式（1 行 1 タスク）:
/// ```text
/// [ ] 牛乳を買う
/// [x] Rust の本を読む
/// ```
#[derive(Debug, Default, PartialEq)]
pub struct TodoList {
    pub items: Vec<Todo>,
}

impl TodoList {
    /// 演習13-6a: テキストを解析する。空行は無視。
    /// "[ ] " か "[x] " で始まらない行があれば Err("{行番号}行目の形式が不正です")（行番号は 1 始まり）。
    /// ヒント: `strip_prefix`
    pub fn parse(text: &str) -> Result<TodoList, String> {
        todo!()
    }

    /// 演習13-6b: ファイル形式のテキストに戻す（各行末に改行）。
    pub fn to_text(&self) -> String {
        todo!()
    }

    /// 演習13-6c: 未完了のタスクを末尾に追加する。
    pub fn add(&mut self, text: &str) {
        todo!()
    }

    /// 演習13-6d: id 番目（1 始まり）を完了にする。範囲外なら Err("{id}番のタスクはありません")。
    pub fn complete(&mut self, id: usize) -> Result<(), String> {
        todo!()
    }

    /// 演習13-6e: 一覧表示用の文字列。
    /// "1. [ ] 牛乳を買う\n2. [x] Rust の本を読む"（最後に改行なし）
    /// タスクが 0 件なら "(タスクはありません)"
    pub fn render(&self) -> String {
        todo!()
    }
}

// ───────────────────────── Step 5: 実行 ─────────────────────────

/// 演習13-7: コマンドを実行し、画面に表示する文字列を返す。
/// - Count  : word_frequencies(.., 10) を "word: n" の行にして改行で連結
/// - Stats  : "lines: {}, words: {}, chars: {}"
/// - Search : ヒットした行を改行で連結（ignore_case に応じて関数を切り替え）
/// - TodoList: ファイルを読み TodoList::render()
/// - TodoAdd : ファイルがなければ空のリストから始める。追加して保存し "追加しました: {text}"
/// - TodoDone: 完了にして保存し "完了しました: {id}"
/// ファイル読み書きのエラーや parse/complete のエラーは `?` でそのまま返す。
/// ヒント: `fs::read_to_string(path)?`、`fs::write(path, s)?`、
///         `String` のエラーは `.map_err(|e| e.into())` か `Err(e.into())` で Box<dyn Error> に。
pub fn run(command: Command) -> Result<String, Box<dyn Error>> {
    todo!()
}
