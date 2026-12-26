// 第13章 模範解答

use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::Path;

// ───────────────────────── Step 1 ─────────────────────────

#[derive(Debug, PartialEq)]
pub enum Command {
    Count { path: String },
    Stats { path: String },
    Search { query: String, path: String, ignore_case: bool },
    TodoList { path: String },
    TodoAdd { path: String, text: String },
    TodoDone { path: String, id: usize },
}

pub fn parse_args(args: &[String]) -> Result<Command, String> {
    let v: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    match v.as_slice() {
        ["count", path] => Ok(Command::Count { path: path.to_string() }),
        ["stats", path] => Ok(Command::Stats { path: path.to_string() }),
        ["search", query, path] => Ok(Command::Search {
            query: query.to_string(),
            path: path.to_string(),
            ignore_case: false,
        }),
        ["search", query, path, "-i" | "--ignore-case"] => Ok(Command::Search {
            query: query.to_string(),
            path: path.to_string(),
            ignore_case: true,
        }),
        ["todo", "list", path] => Ok(Command::TodoList { path: path.to_string() }),
        ["todo", "add", path, text @ ..] if !text.is_empty() => Ok(Command::TodoAdd {
            path: path.to_string(),
            text: text.join(" "),
        }),
        ["todo", "done", path, id] => {
            let id: usize = id
                .parse()
                .map_err(|_| format!("番号は正の整数で指定してください: {id}"))?;
            if id == 0 {
                return Err("番号は 1 から始まります".to_string());
            }
            Ok(Command::TodoDone { path: path.to_string(), id })
        }
        [] => Err("コマンドを指定してください".to_string()),
        [cmd, ..] => Err(format!("引数が正しくありません: {cmd}")),
    }
}

// ───────────────────────── Step 2 ─────────────────────────

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents.lines().filter(|line| line.contains(query)).collect()
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    contents
        .lines()
        .filter(|line| line.to_lowercase().contains(&query))
        .collect()
}

// ───────────────────────── Step 3 ─────────────────────────

#[derive(Debug, PartialEq)]
pub struct Stats {
    pub lines: usize,
    pub words: usize,
    pub chars: usize,
}

pub fn stats(contents: &str) -> Stats {
    Stats {
        lines: contents.lines().count(),
        words: contents.split_whitespace().count(),
        chars: contents.chars().count(),
    }
}

pub fn word_frequencies(contents: &str, top: usize) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for word in contents
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    // 回数の降順 → 単語の昇順
    list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    list.truncate(top);
    list
}

// ───────────────────────── Step 4 ─────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct Todo {
    pub text: String,
    pub done: bool,
}

#[derive(Debug, Default, PartialEq)]
pub struct TodoList {
    pub items: Vec<Todo>,
}

impl TodoList {
    pub fn parse(text: &str) -> Result<TodoList, String> {
        let mut items = Vec::new();
        for (i, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let todo = if let Some(rest) = line.strip_prefix("[ ] ") {
                Todo { text: rest.to_string(), done: false }
            } else if let Some(rest) = line.strip_prefix("[x] ") {
                Todo { text: rest.to_string(), done: true }
            } else {
                return Err(format!("{}行目の形式が不正です", i + 1));
            };
            items.push(todo);
        }
        Ok(TodoList { items })
    }

    pub fn to_text(&self) -> String {
        self.items
            .iter()
            .map(|t| format!("[{}] {}\n", if t.done { "x" } else { " " }, t.text))
            .collect()
    }

    pub fn add(&mut self, text: &str) {
        self.items.push(Todo { text: text.to_string(), done: false });
    }

    pub fn complete(&mut self, id: usize) -> Result<(), String> {
        // id は 1 始まり。0 のとき checked_sub が None になる
        let item = id
            .checked_sub(1)
            .and_then(|i| self.items.get_mut(i))
            .ok_or_else(|| format!("{id}番のタスクはありません"))?;
        item.done = true;
        Ok(())
    }

    pub fn render(&self) -> String {
        if self.items.is_empty() {
            return "(タスクはありません)".to_string();
        }
        self.items
            .iter()
            .enumerate()
            .map(|(i, t)| format!("{}. [{}] {}", i + 1, if t.done { "x" } else { " " }, t.text))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

// ───────────────────────── Step 5 ─────────────────────────

fn load_todos(path: &str) -> Result<TodoList, Box<dyn Error>> {
    if Path::new(path).exists() {
        Ok(TodoList::parse(&fs::read_to_string(path)?)?) // String → Box<dyn Error> は ? で自動変換
    } else {
        Ok(TodoList::default())
    }
}

pub fn run(command: Command) -> Result<String, Box<dyn Error>> {
    let output = match command {
        Command::Count { path } => {
            let contents = fs::read_to_string(path)?;
            word_frequencies(&contents, 10)
                .iter()
                .map(|(w, n)| format!("{w}: {n}"))
                .collect::<Vec<_>>()
                .join("\n")
        }
        Command::Stats { path } => {
            let s = stats(&fs::read_to_string(path)?);
            format!("lines: {}, words: {}, chars: {}", s.lines, s.words, s.chars)
        }
        Command::Search { query, path, ignore_case } => {
            let contents = fs::read_to_string(path)?;
            let hits = if ignore_case {
                search_case_insensitive(&query, &contents)
            } else {
                search(&query, &contents)
            };
            hits.join("\n")
        }
        Command::TodoList { path } => {
            let list = TodoList::parse(&fs::read_to_string(path)?)?;
            list.render()
        }
        Command::TodoAdd { path, text } => {
            let mut list = load_todos(&path)?;
            list.add(&text);
            fs::write(&path, list.to_text())?;
            format!("追加しました: {text}")
        }
        Command::TodoDone { path, id } => {
            let mut list = TodoList::parse(&fs::read_to_string(&path)?)?;
            list.complete(id)?;
            fs::write(&path, list.to_text())?;
            format!("完了しました: {id}")
        }
    };
    Ok(output)
}
