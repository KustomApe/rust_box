use ch01_hello::*;

#[test]
fn ex1_1_greeting() {
    assert_eq!(greeting(), "Hello, Rust!");
}

#[test]
fn ex1_2_greet() {
    assert_eq!(greet("Ferris"), "Hello, Ferris!");
    assert_eq!(greet("世界"), "Hello, 世界!");
}

#[test]
fn ex1_3_add() {
    assert_eq!(add(2, 3), 5);
    assert_eq!(add(-10, 4), -6);
}
