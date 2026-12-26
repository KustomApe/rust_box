use ch06_collections::*;
use std::collections::HashMap;

#[test]
fn ex6_1_sum_evens() {
    assert_eq!(sum_evens(&[1, 2, 3, 4]), 6);
    assert_eq!(sum_evens(&[1, 3]), 0);
    assert_eq!(sum_evens(&[-2, 5, 10]), 8);
}

#[test]
fn ex6_2_squares() {
    assert_eq!(squares(4), vec![1, 4, 9, 16]);
    assert_eq!(squares(0), Vec::<u32>::new());
}

#[test]
fn ex6_3_remove_duplicates() {
    assert_eq!(remove_duplicates(&[3, 1, 3, 2, 1]), vec![3, 1, 2]);
    assert_eq!(remove_duplicates(&[]), Vec::<i32>::new());
}

#[test]
fn ex6_4_reverse_words() {
    assert_eq!(reverse_words("hello  rust world"), "world rust hello");
    assert_eq!(reverse_words("one"), "one");
    assert_eq!(reverse_words(""), "");
}

#[test]
fn ex6_5_capitalize() {
    assert_eq!(capitalize("rust"), "Rust");
    assert_eq!(capitalize("élan"), "Élan");
    assert_eq!(capitalize("A"), "A");
    assert_eq!(capitalize(""), "");
}

#[test]
fn ex6_6_word_count() {
    let m = word_count("the cat The dog");
    let mut expected = HashMap::new();
    expected.insert("the".to_string(), 2);
    expected.insert("cat".to_string(), 1);
    expected.insert("dog".to_string(), 1);
    assert_eq!(m, expected);
    assert!(word_count("").is_empty());
}

#[test]
fn ex6_7_group_by_length() {
    let m = group_by_length(&["a", "bb", "c", "日本"]);
    assert_eq!(m.len(), 2);
    assert_eq!(m[&1], vec!["a", "c"]);
    assert_eq!(m[&2], vec!["bb", "日本"]);
}

#[test]
fn ex6_8_most_frequent_char() {
    assert_eq!(most_frequent_char("hello world"), Some('l'));
    assert_eq!(most_frequent_char("abab"), Some('a'));
    assert_eq!(most_frequent_char("b a a b b"), Some('b'));
    assert_eq!(most_frequent_char("   "), None);
    assert_eq!(most_frequent_char(""), None);
}
