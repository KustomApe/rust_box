// 第11章 模範解答

use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;

pub fn boxed_sum(values: &[Box<i32>]) -> i32 {
    values.iter().map(|b| **b).sum() // &Box<i32> → Box<i32> → i32
}

#[derive(Debug, PartialEq)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    pub fn from_slice(values: &[i32]) -> List {
        let mut list = List::Nil;
        for &v in values.iter().rev() {
            list = List::Cons(v, Box::new(list));
        }
        list
    }

    pub fn sum(&self) -> i32 {
        match self {
            List::Cons(v, rest) => v + rest.sum(),
            List::Nil => 0,
        }
    }

    pub fn len(&self) -> usize {
        match self {
            List::Cons(_, rest) => 1 + rest.len(),
            List::Nil => 0,
        }
    }
}

#[derive(Debug)]
pub enum Tree {
    Leaf,
    Node(Box<Tree>, i32, Box<Tree>),
}

impl Tree {
    pub fn new() -> Tree {
        Tree::Leaf
    }

    pub fn insert(&mut self, value: i32) {
        match self {
            Tree::Leaf => {
                *self = Tree::Node(Box::new(Tree::Leaf), value, Box::new(Tree::Leaf));
            }
            Tree::Node(left, v, right) => {
                if value < *v {
                    left.insert(value);
                } else {
                    right.insert(value);
                }
            }
        }
    }

    pub fn to_sorted_vec(&self) -> Vec<i32> {
        match self {
            Tree::Leaf => Vec::new(),
            Tree::Node(left, v, right) => {
                let mut out = left.to_sorted_vec();
                out.push(*v);
                out.extend(right.to_sorted_vec());
                out
            }
        }
    }
}

pub fn make_shared(value: String) -> (Rc<String>, Rc<String>) {
    let a = Rc::new(value);
    let b = Rc::clone(&a); // 中身はコピーせず、カウントだけ増やす
    (a, b)
}

pub fn increment_all(cells: &[Rc<RefCell<i32>>]) {
    for cell in cells {
        *cell.borrow_mut() += 1;
    }
}

pub struct MyBox<T>(T);

impl<T> MyBox<T> {
    pub fn new(value: T) -> MyBox<T> {
        MyBox(value)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

pub struct DropLogger {
    pub name: String,
    pub log: Rc<RefCell<Vec<String>>>,
}

impl Drop for DropLogger {
    fn drop(&mut self) {
        self.log.borrow_mut().push(format!("drop {}", self.name));
    }
}
