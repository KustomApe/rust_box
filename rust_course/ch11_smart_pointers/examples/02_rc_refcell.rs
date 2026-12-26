// 実行: cargo run -p ch11_smart_pointers --example 02_rc_refcell
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Account {
    owner: String,
    balance: i64,
}

fn main() {
    // Rc: 複数の所有者を持てる（参照カウント）。中身は読み取り専用
    let a = Rc::new(String::from("共有データ"));
    let b = Rc::clone(&a);
    println!("{a} / {b} / count = {}", Rc::strong_count(&a));
    {
        let _c = Rc::clone(&a);
        println!("count (スコープ内) = {}", Rc::strong_count(&a));
    }
    println!("count (スコープ外) = {}", Rc::strong_count(&a));

    // RefCell: 不変参照しかなくても、実行時チェックで書き換えられる（内部可変性）
    let account = Rc::new(RefCell::new(Account { owner: "Ferris".into(), balance: 100 }));
    let wallet_app = Rc::clone(&account);
    let bank_app = Rc::clone(&account);

    wallet_app.borrow_mut().balance -= 30;
    bank_app.borrow_mut().balance += 50;
    println!("{:?}", account.borrow());

    // 借用ルール違反は「実行時」に検出される
    let r1 = account.borrow_mut();
    let r2 = account.try_borrow(); // borrow() だと panic する
    println!("同時に借用できた? {}", r2.is_ok());
    drop(r1);
    println!("owner = {}", account.borrow().owner);
}
