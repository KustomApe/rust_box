use ch08_generics_traits::*;

#[test]
fn ex8_1_largest() {
    assert_eq!(largest(&[3, 7, 2]), 7);
    assert_eq!(largest(&['a', 'z', 'm']), 'z');
    assert_eq!(largest(&[1.5, -2.0]), 1.5);
}

#[test]
fn ex8_2_swap() {
    assert_eq!(Pair::new(1, 2).swap(), Pair::new(2, 1));
    assert_eq!(
        Pair::new("a".to_string(), "b".to_string()).swap(),
        Pair::new("b".to_string(), "a".to_string())
    );
}

#[test]
fn ex8_3_larger() {
    assert_eq!(*Pair::new(3, 9).larger(), 9);
    assert_eq!(*Pair::new("pear", "apple").larger(), "pear");
}

#[test]
fn ex8_4_shapes() {
    let c = Circle { radius: 1.0 };
    let r = Rect { width: 2.0, height: 3.0 };
    assert!((c.area() - std::f64::consts::PI).abs() < 1e-9);
    assert_eq!(r.area(), 6.0);
    assert_eq!(c.name(), "円");
    assert_eq!(r.name(), "図形");
}

#[test]
fn ex8_5_total_area() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Rect { width: 2.0, height: 3.0 }),
        Box::new(Rect { width: 1.0, height: 1.0 }),
    ];
    assert_eq!(total_area(&shapes), 7.0);
    assert_eq!(total_area(&[]), 0.0);
}

#[test]
fn ex8_6_display() {
    assert_eq!(Point { x: 1, y: -2 }.to_string(), "(1, -2)");
    assert_eq!(format!("P={}", Point { x: 0, y: 0 }), "P=(0, 0)");
}

#[test]
fn ex8_7_longest() {
    assert_eq!(longest("hello", "hi"), "hello");
    assert_eq!(longest("a", "bcd"), "bcd");
    assert_eq!(longest("ab", "cd"), "ab");
}

#[test]
fn ex8_8_stack() {
    let mut s: Stack<i32> = Stack::new();
    assert!(s.is_empty());
    s.push(1);
    s.push(2);
    assert_eq!(s.len(), 2);
    assert_eq!(s.peek(), Some(&2));
    assert_eq!(s.pop(), Some(2));
    assert_eq!(s.pop(), Some(1));
    assert_eq!(s.pop(), None);
    assert!(s.is_empty());
}
