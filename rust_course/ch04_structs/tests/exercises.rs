use ch04_structs::*;

#[test]
fn ex4_1_area() {
    let r = Rectangle { width: 30, height: 50 };
    assert_eq!(r.area(), 1500);
    assert_eq!(Rectangle { width: 0, height: 9 }.area(), 0);
}

#[test]
fn ex4_2_can_hold() {
    let big = Rectangle { width: 30, height: 50 };
    let small = Rectangle { width: 10, height: 40 };
    let wide = Rectangle { width: 60, height: 45 };
    assert!(big.can_hold(&small));
    assert!(!small.can_hold(&big));
    assert!(!big.can_hold(&wide));
    assert!(big.can_hold(&big.clone()));
}

#[test]
fn ex4_3_square() {
    let sq = Rectangle::square(7);
    assert_eq!(sq, Rectangle { width: 7, height: 7 });
    assert_eq!(sq.area(), 49);
}

#[test]
fn ex4_4_distance() {
    let a = Point { x: 0.0, y: 0.0 };
    let b = Point { x: 3.0, y: 4.0 };
    assert!((a.distance(&b) - 5.0).abs() < 1e-9);
    assert!((b.distance(&a) - 5.0).abs() < 1e-9);
    assert_eq!(a.distance(&a), 0.0);
}

#[test]
fn ex4_5_counter() {
    let mut c = Counter::new();
    assert_eq!(c.get(), 0);
    c.increment();
    c.increment();
    c.increment();
    assert_eq!(c.get(), 3);
    c.reset();
    assert_eq!(c.get(), 0);
}

#[test]
fn ex4_6_bank_account() {
    let mut acc = BankAccount::new("Ferris");
    assert_eq!(acc.owner, "Ferris");
    assert_eq!(acc.balance(), 0);
    acc.deposit(1000);
    assert_eq!(acc.balance(), 1000);
    assert!(acc.withdraw(300));
    assert_eq!(acc.balance(), 700);
    assert!(!acc.withdraw(701)); // 残高不足
    assert_eq!(acc.balance(), 700); // 変わらない
    assert!(acc.withdraw(700));
    assert_eq!(acc.balance(), 0);
}

#[test]
fn ex4_7_color_to_hex() {
    assert_eq!(Color(255, 0, 128).to_hex(), "#ff0080");
    assert_eq!(Color(0, 0, 0).to_hex(), "#000000");
    assert_eq!(Color(18, 52, 86).to_hex(), "#123456");
}

#[test]
fn ex4_8_scale() {
    let r = Rectangle { width: 2, height: 3 };
    let r2 = r.scale(4);
    // r はムーブされたのでもう使えない
    assert_eq!(r2, Rectangle { width: 8, height: 12 });
}
