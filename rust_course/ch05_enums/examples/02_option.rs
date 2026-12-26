// 実行: cargo run -p ch05_enums --example 02_option

// Rust に null はない。「値がないかもしれない」は Option<T> で表す
//   enum Option<T> { Some(T), None }

fn find_index(names: &[&str], target: &str) -> Option<usize> {
    for (i, name) in names.iter().enumerate() {
        if *name == target {
            return Some(i);
        }
    }
    None
}

fn main() {
    let names = ["Alice", "Bob", "Carol"];

    // 1. match で取り出す
    match find_index(&names, "Bob") {
        Some(i) => println!("Bob は {i} 番目"),
        None => println!("Bob はいない"),
    }

    // 2. if let（1パターンだけ気にするとき）
    if let Some(i) = find_index(&names, "Carol") {
        println!("Carol は {i} 番目");
    }

    // 3. let else（取り出せなければ早期リターン）
    let Some(i) = find_index(&names, "Alice") else {
        println!("見つからない");
        return;
    };
    println!("Alice は {i} 番目");

    // 4. 便利メソッド
    let missing = find_index(&names, "Dave");
    println!("unwrap_or: {}", missing.unwrap_or(999));
    println!("map: {:?}", find_index(&names, "Bob").map(|i| i * 10));
    println!("is_some: {}", missing.is_some());

    // unwrap() は None だと panic する。学習・テスト以外では慎重に
    // let x = missing.unwrap(); // ← panic!
}
