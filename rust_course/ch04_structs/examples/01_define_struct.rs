// 実行: cargo run -p ch04_structs --example 01_define_struct

// #[derive(Debug)] を付けると {:?} で表示できるようになる
#[derive(Debug)]
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

// タプル構造体: フィールド名なし
#[derive(Debug)]
struct Color(u8, u8, u8);

// ユニット様構造体: フィールドなし（トレイト実装の目印などに使う）
#[derive(Debug)]
struct AlwaysEqual;

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username, // フィールド初期化省略記法（変数名とフィールド名が同じとき）
        email,
        sign_in_count: 1,
    }
}

fn main() {
    // インスタンスの生成
    let mut user1 = build_user(
        String::from("ferris@example.com"),
        String::from("ferris"),
    );
    // フィールドへのアクセスと変更（インスタンス全体が mut である必要がある）
    user1.email = String::from("crab@example.com");
    println!("{}: {}", user1.username, user1.email);

    // 構造体更新記法: 残りのフィールドを user1 から持ってくる
    let user2 = User {
        email: String::from("another@example.com"),
        ..user1
    };
    // 注意: username(String) が user1 から user2 にムーブされたので、
    // user1.username はもう使えない（user1.active などの Copy 型は使える）
    println!("{:?}", user2);
    println!("user1.active = {}, sign_in_count = {}", user1.active, user1.sign_in_count);

    // {:#?} は整形して表示
    println!("{:#?}", user2);

    let black = Color(0, 0, 0);
    println!("black = {:?}, RGB = ({}, {}, {})", black, black.0, black.1, black.2);

    let unit = AlwaysEqual;
    println!("{:?}", unit);

    // dbg! マクロ: ファイル名・行番号つきで値を表示し、値をそのまま返す
    let width = dbg!(30 * 2);
    println!("width = {width}");
}
