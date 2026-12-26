use ch03_ownership::*;

#[test]
fn ex3_1_byte_len() {
    let s = String::from("hello");
    assert_eq!(byte_len(&s), 5);
    // 借りただけなので s はまだ使える
    assert_eq!(s, "hello");
    // 日本語は UTF-8 で1文字3バイト
    assert_eq!(byte_len(&String::from("あい")), 6);
}

#[test]
fn ex3_2_add_exclamation() {
    let mut s = String::from("hello");
    add_exclamation(&mut s);
    assert_eq!(s, "hello!");
    add_exclamation(&mut s);
    assert_eq!(s, "hello!!");
}

#[test]
fn ex3_3_shout() {
    let s = String::from("rust is fun");
    let loud = shout(s);
    // s はムーブされたのでもう使えない
    assert_eq!(loud, "RUST IS FUN");
}

#[test]
fn ex3_4_sum() {
    assert_eq!(sum(&[]), 0);
    assert_eq!(sum(&[1, 2, 3, 4]), 10);
    let v = vec![10, -5, 7];
    assert_eq!(sum(&v), 12);
    assert_eq!(sum(&v[1..]), 2); // スライスの一部も渡せる
}

#[test]
fn ex3_5_double_all() {
    let mut arr = [1, 2, 3];
    double_all(&mut arr);
    assert_eq!(arr, [2, 4, 6]);
    let mut v = vec![5, -1];
    double_all(&mut v);
    assert_eq!(v, vec![10, -2]);
}

#[test]
fn ex3_6_first_word() {
    assert_eq!(first_word("hello world"), "hello");
    assert_eq!(first_word("single"), "single");
    assert_eq!(first_word(""), "");
    let s = String::from("borrow checker rocks");
    assert_eq!(first_word(&s), "borrow"); // &String は &str として渡せる
}

#[test]
fn ex3_7_longest_word() {
    assert_eq!(longest_word("I love the Rust programming language"), "programming");
    assert_eq!(longest_word("aa bb cc"), "aa");
    assert_eq!(longest_word("   spaced   out  "), "spaced");
    assert_eq!(longest_word(""), "");
}

#[test]
fn ex3_8_split_half() {
    let data = [1, 2, 3, 4, 5];
    let (a, b) = split_half(&data);
    assert_eq!(a, &[1, 2]);
    assert_eq!(b, &[3, 4, 5]);
    let (a, b) = split_half(&[1, 2, 3, 4]);
    assert_eq!(a, &[1, 2]);
    assert_eq!(b, &[3, 4]);
    let (a, b) = split_half(&[]);
    assert!(a.is_empty() && b.is_empty());
}
