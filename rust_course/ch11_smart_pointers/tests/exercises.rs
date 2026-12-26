use ch11_smart_pointers::*;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn ex11_1_boxed_sum() {
    let v = vec![Box::new(1), Box::new(2), Box::new(3)];
    assert_eq!(boxed_sum(&v), 6);
    assert_eq!(boxed_sum(&[]), 0);
}

#[test]
fn ex11_2_list_from_slice() {
    use List::{Cons, Nil};
    assert_eq!(
        List::from_slice(&[1, 2]),
        Cons(1, Box::new(Cons(2, Box::new(Nil))))
    );
    assert_eq!(List::from_slice(&[]), Nil);
}

#[test]
fn ex11_3_list_sum_len() {
    let list = List::from_slice(&[1, 2, 3, 4]);
    assert_eq!(list.sum(), 10);
    assert_eq!(list.len(), 4);
    assert_eq!(List::Nil.len(), 0);
}

#[test]
fn ex11_4_tree() {
    let mut t = Tree::new();
    for v in [5, 3, 8, 1, 4, 9, 5] {
        t.insert(v);
    }
    assert_eq!(t.to_sorted_vec(), vec![1, 3, 4, 5, 5, 8, 9]);
    assert_eq!(Tree::new().to_sorted_vec(), Vec::<i32>::new());
}

#[test]
fn ex11_5_make_shared() {
    let (a, b) = make_shared(String::from("rust"));
    assert!(Rc::ptr_eq(&a, &b));
    assert_eq!(Rc::strong_count(&a), 2);
    drop(b);
    assert_eq!(Rc::strong_count(&a), 1);
    assert_eq!(*a, "rust");
}

#[test]
fn ex11_6_increment_all() {
    let shared = Rc::new(RefCell::new(10));
    let cells = vec![Rc::clone(&shared), Rc::new(RefCell::new(0)), Rc::clone(&shared)];
    increment_all(&cells);
    assert_eq!(*shared.borrow(), 12); // 同じセルが 2 回入っている
    assert_eq!(*cells[1].borrow(), 1);
}

fn str_len(s: &str) -> usize {
    s.len()
}

#[test]
fn ex11_7_deref() {
    let b = MyBox::new(5);
    assert_eq!(*b, 5);
    let s = MyBox::new(String::from("hello"));
    // &MyBox<String> → &String → &str と自動で変換される（参照外し型強制）
    assert_eq!(str_len(&s), 5);
}

#[test]
fn ex11_7_drop() {
    let log = Rc::new(RefCell::new(Vec::new()));
    {
        let _a = DropLogger { name: "a".into(), log: Rc::clone(&log) };
        let _b = DropLogger { name: "b".into(), log: Rc::clone(&log) };
    } // 宣言と逆順に破棄される
    assert_eq!(*log.borrow(), vec!["drop b", "drop a"]);
    let c = DropLogger { name: "c".into(), log: Rc::clone(&log) };
    drop(c); // 明示的に早めに破棄
    assert_eq!(log.borrow().last().unwrap(), "drop c");
}
