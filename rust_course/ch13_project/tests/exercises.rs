use ch13_project::*;
use std::fs;
use std::path::PathBuf;

fn args(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}

/// テストごとに重ならない一時ファイルのパス
fn temp_path(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("ch13_{}_{}", std::process::id(), name));
    let _ = fs::remove_file(&p);
    p
}

const POEM: &str = "\
Rust is fast.
rust is safe.
Trust the compiler.
";

// ── Step 1 ──
#[test]
fn ex13_1_parse_args_ok() {
    assert_eq!(parse_args(&args("count a.txt")), Ok(Command::Count { path: "a.txt".into() }));
    assert_eq!(parse_args(&args("stats a.txt")), Ok(Command::Stats { path: "a.txt".into() }));
    assert_eq!(
        parse_args(&args("search rust a.txt")),
        Ok(Command::Search { query: "rust".into(), path: "a.txt".into(), ignore_case: false })
    );
    assert_eq!(
        parse_args(&args("search rust a.txt -i")),
        Ok(Command::Search { query: "rust".into(), path: "a.txt".into(), ignore_case: true })
    );
    assert_eq!(
        parse_args(&args("search rust a.txt --ignore-case")),
        Ok(Command::Search { query: "rust".into(), path: "a.txt".into(), ignore_case: true })
    );
    assert_eq!(parse_args(&args("todo list t.txt")), Ok(Command::TodoList { path: "t.txt".into() }));
    assert_eq!(
        parse_args(&args("todo add t.txt 牛乳 を 買う")),
        Ok(Command::TodoAdd { path: "t.txt".into(), text: "牛乳 を 買う".into() })
    );
    assert_eq!(
        parse_args(&args("todo done t.txt 2")),
        Ok(Command::TodoDone { path: "t.txt".into(), id: 2 })
    );
}

#[test]
fn ex13_1_parse_args_err() {
    for bad in ["", "count", "count a b", "search q", "search q f -x", "hello x",
                "todo", "todo list", "todo add t.txt", "todo done t.txt abc", "todo done t.txt 0"] {
        assert!(parse_args(&args(bad)).is_err(), "Err になるべき: {bad:?}");
    }
}

// ── Step 2 ──
#[test]
fn ex13_2_search() {
    assert_eq!(search("rust", POEM), vec!["rust is safe.", "Trust the compiler."]);
    assert_eq!(search("Go", POEM), Vec::<&str>::new());
}

#[test]
fn ex13_3_search_case_insensitive() {
    assert_eq!(
        search_case_insensitive("RUST", POEM),
        vec!["Rust is fast.", "rust is safe.", "Trust the compiler."]
    );
}

// ── Step 3 ──
#[test]
fn ex13_4_stats() {
    assert_eq!(stats(POEM), Stats { lines: 3, words: 9, chars: 48 });
    assert_eq!(stats("こんにちは 世界"), Stats { lines: 1, words: 2, chars: 8 });
    assert_eq!(stats(""), Stats { lines: 0, words: 0, chars: 0 });
}

#[test]
fn ex13_5_word_frequencies() {
    let r = word_frequencies(POEM, 3);
    assert_eq!(r, vec![("is".to_string(), 2), ("rust".to_string(), 2), ("compiler".to_string(), 1)]);
    let r = word_frequencies("a, b! A? b-a", 10);
    assert_eq!(r, vec![("a".to_string(), 3), ("b".to_string(), 2)]);
    assert!(word_frequencies("", 5).is_empty());
}

// ── Step 4 ──
#[test]
fn ex13_6_todo_parse_and_text() {
    let text = "[ ] 牛乳を買う\n\n[x] 本を読む\n";
    let list = TodoList::parse(text).unwrap();
    assert_eq!(
        list.items,
        vec![
            Todo { text: "牛乳を買う".into(), done: false },
            Todo { text: "本を読む".into(), done: true },
        ]
    );
    assert_eq!(list.to_text(), "[ ] 牛乳を買う\n[x] 本を読む\n");
    assert_eq!(TodoList::parse("[ ] ok\nおかしな行"), Err("2行目の形式が不正です".to_string()));
    assert_eq!(TodoList::parse("").unwrap(), TodoList::default());
}

#[test]
fn ex13_6_todo_add_complete_render() {
    let mut list = TodoList::default();
    assert_eq!(list.render(), "(タスクはありません)");
    list.add("掃除");
    list.add("洗濯");
    assert_eq!(list.complete(2), Ok(()));
    assert_eq!(list.render(), "1. [ ] 掃除\n2. [x] 洗濯");
    assert_eq!(list.complete(3), Err("3番のタスクはありません".to_string()));
    assert!(list.complete(0).is_err());
}

// ── Step 5 ──
#[test]
fn ex13_7_run_text_commands() {
    let path = temp_path("poem.txt");
    fs::write(&path, POEM).unwrap();
    let p = path.to_string_lossy().to_string();

    assert_eq!(run(Command::Stats { path: p.clone() }).unwrap(), "lines: 3, words: 9, chars: 48");
    assert_eq!(
        run(Command::Search { query: "rust".into(), path: p.clone(), ignore_case: false }).unwrap(),
        "rust is safe.\nTrust the compiler."
    );
    assert_eq!(
        run(Command::Search { query: "FAST".into(), path: p.clone(), ignore_case: true }).unwrap(),
        "Rust is fast."
    );
    let count = run(Command::Count { path: p.clone() }).unwrap();
    assert!(count.starts_with("is: 2\nrust: 2\n"), "{count}");

    fs::remove_file(&path).unwrap();
    assert!(run(Command::Stats { path: p }).is_err()); // 存在しないファイル
}

#[test]
fn ex13_7_run_todo_commands() {
    let path = temp_path("todo.txt");
    let p = path.to_string_lossy().to_string();

    // ファイルがなくても add できる
    assert_eq!(run(Command::TodoAdd { path: p.clone(), text: "牛乳".into() }).unwrap(), "追加しました: 牛乳");
    run(Command::TodoAdd { path: p.clone(), text: "パン".into() }).unwrap();
    assert_eq!(run(Command::TodoDone { path: p.clone(), id: 1 }).unwrap(), "完了しました: 1");
    assert_eq!(run(Command::TodoList { path: p.clone() }).unwrap(), "1. [x] 牛乳\n2. [ ] パン");
    assert_eq!(fs::read_to_string(&path).unwrap(), "[x] 牛乳\n[ ] パン\n");
    assert!(run(Command::TodoDone { path: p.clone(), id: 9 }).is_err());

    fs::remove_file(&path).unwrap();
}
