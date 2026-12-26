use ch05_enums::*;

#[test]
fn ex5_1_opposite() {
    assert_eq!(opposite(Direction::North), Direction::South);
    assert_eq!(opposite(Direction::South), Direction::North);
    assert_eq!(opposite(Direction::East), Direction::West);
    assert_eq!(opposite(Direction::West), Direction::East);
}

#[test]
fn ex5_2_area() {
    let eps = 1e-9;
    assert!((area(&Shape::Circle { radius: 1.0 }) - std::f64::consts::PI).abs() < eps);
    assert!((area(&Shape::Rectangle { width: 3.0, height: 4.0 }) - 12.0).abs() < eps);
    assert!((area(&Shape::Triangle { base: 3.0, height: 4.0 }) - 6.0).abs() < eps);
}

#[test]
fn ex5_3_classify() {
    assert_eq!(classify(-5), "negative");
    assert_eq!(classify(0), "zero");
    assert_eq!(classify(1), "small");
    assert_eq!(classify(9), "small");
    assert_eq!(classify(10), "large");
}

#[test]
fn ex5_4_safe_div() {
    assert_eq!(safe_div(10, 2), Some(5));
    assert_eq!(safe_div(1, 0), None);
}

#[test]
fn ex5_5_first_even() {
    assert_eq!(first_even(&[1, 3, 4, 6]), Some(4));
    assert_eq!(first_even(&[1, 3, 5]), None);
    assert_eq!(first_even(&[]), None);
}

#[test]
fn ex5_6_add_options() {
    assert_eq!(add_options(Some(1), Some(2)), Some(3));
    assert_eq!(add_options(None, Some(2)), None);
    assert_eq!(add_options(Some(1), None), None);
}

#[test]
fn ex5_7_describe() {
    assert_eq!(describe(&Message::Quit), "quit");
    assert_eq!(describe(&Message::Move { x: 3, y: -4 }), "move to (3, -4)");
    assert_eq!(describe(&Message::Write("hello".into())), "write: hello");
    assert_eq!(describe(&Message::ChangeColor(255, 128, 0)), "#ff8000");
}

#[test]
fn ex5_8_collect_writes() {
    let msgs = vec![
        Message::Write("ab".into()),
        Message::Quit,
        Message::Write("cd".into()),
        Message::Move { x: 0, y: 0 },
    ];
    assert_eq!(collect_writes(&msgs), "abcd");
    assert_eq!(collect_writes(&[]), "");
}
