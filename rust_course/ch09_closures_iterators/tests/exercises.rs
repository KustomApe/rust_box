use ch09_closures_iterators::*;

#[test]
fn ex9_1_apply_twice() {
    assert_eq!(apply_twice(|x| x + 3, 1), 7);
    assert_eq!(apply_twice(|x| x * x, 3), 81);
}

#[test]
fn ex9_2_make_adder() {
    let add5 = make_adder(5);
    assert_eq!(add5(10), 15);
    assert_eq!(add5(-5), 0);
    assert_eq!(make_adder(100)(1), 101);
}

#[test]
fn ex9_3_make_counter() {
    let mut c = make_counter();
    assert_eq!(c(), 1);
    assert_eq!(c(), 2);
    assert_eq!(c(), 3);
    let mut c2 = make_counter();
    assert_eq!(c2(), 1);
}

#[test]
fn ex9_4_squares_of_evens() {
    assert_eq!(squares_of_evens(&[1, 2, 3, 4]), vec![4, 16]);
    assert_eq!(squares_of_evens(&[1, 3]), Vec::<i32>::new());
    assert_eq!(squares_of_evens(&[-2, 0]), vec![4, 0]);
}

#[test]
fn ex9_5_dot_product() {
    assert_eq!(dot_product(&[1, 2, 3], &[4, 5, 6]), 32);
    assert_eq!(dot_product(&[1, 2], &[3, 4, 100]), 11);
    assert_eq!(dot_product(&[], &[1]), 0);
}

#[test]
fn ex9_6_capitalize_words() {
    assert_eq!(capitalize_words("hello rust world"), "Hello Rust World");
    assert_eq!(capitalize_words("  a   b "), "A B");
    assert_eq!(capitalize_words(""), "");
}

#[test]
fn ex9_7_first_long_word() {
    assert_eq!(first_long_word(&["a", "abc", "abcd"], 3), Some("abc"));
    assert_eq!(first_long_word(&["a", "b"], 2), None);
}

#[test]
fn ex9_8_fibonacci() {
    let v: Vec<u64> = Fibonacci::new().take(10).collect();
    assert_eq!(v, vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
    // 自作イテレータでも標準のアダプタがそのまま使える
    let even_sum: u64 = Fibonacci::new().take_while(|&x| x < 100).filter(|x| x % 2 == 0).sum();
    assert_eq!(even_sum, 0 + 2 + 8 + 34);
}
