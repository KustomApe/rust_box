// 第11章 演習
// `todo!()` を消して関数を完成させ、`../scripts/check.sh 11` でテストを通そう。
#![allow(unused_variables, dead_code, unused_imports)]

use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;

/// 演習11-1: Box に入った整数の合計を返す。
/// ヒント: `*b` で Box の中身を取り出せる（参照外し）。
pub fn boxed_sum(values: &[Box<i32>]) -> i32 {
    todo!()
}

/// 再帰的なデータ構造: 連結リスト（cons リスト）。
/// `Box` がないと「サイズが無限」になりコンパイルできない。
#[derive(Debug, PartialEq)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    /// 演習11-2: スライスからリストを作る。
    /// 例: from_slice(&[1, 2]) => Cons(1, Box(Cons(2, Box(Nil))))
    /// ヒント: 後ろから組み立てる（`iter().rev()`）と簡単。
    pub fn from_slice(values: &[i32]) -> List {
        todo!()
    }

    /// 演習11-3: 要素の合計を返す（再帰で書いてみよう）。
    pub fn sum(&self) -> i32 {
        todo!()
    }

    /// 演習11-3: 要素数を返す。
    pub fn len(&self) -> usize {
        todo!()
    }
}

/// 二分探索木（BST）。左の子 < 自分 <= 右の子。
#[derive(Debug)]
pub enum Tree {
    Leaf,
    Node(Box<Tree>, i32, Box<Tree>),
}

impl Tree {
    pub fn new() -> Tree {
        Tree::Leaf
    }

    /// 演習11-4: 値を挿入する。
    /// ヒント: `match self { Tree::Leaf => *self = ..., Tree::Node(left, v, right) => ... }`
    pub fn insert(&mut self, value: i32) {
        todo!()
    }

    /// 演習11-4: 中間順（左→自分→右）で値を集めると昇順になる。
    pub fn to_sorted_vec(&self) -> Vec<i32> {
        todo!()
    }
}

/// 演習11-5: 同じ String を共有する 2 つの Rc を返す。
/// （2 つの Rc は同じ値を指し、参照カウントは 2 になる）
/// ヒント: `Rc::new` と `Rc::clone`
pub fn make_shared(value: String) -> (Rc<String>, Rc<String>) {
    todo!()
}

/// 演習11-6: 共有された各セルの値に 1 を足す。
/// `Rc<RefCell<T>>` は「共有しつつ書き換えたい」ときの定番の組み合わせ。
/// ヒント: `cell.borrow_mut()`
pub fn increment_all(cells: &[Rc<RefCell<i32>>]) {
    todo!()
}

/// 自作のスマートポインタ。
pub struct MyBox<T>(T);

impl<T> MyBox<T> {
    pub fn new(value: T) -> MyBox<T> {
        MyBox(value)
    }
}

/// 演習11-7: Deref を実装して `*my_box` で中身を参照できるようにする。
impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        todo!()
    }
}

/// スコープを抜けたときにログを残す型。
pub struct DropLogger {
    pub name: String,
    pub log: Rc<RefCell<Vec<String>>>,
}

/// 演習11-7: Drop を実装し、破棄時に log へ "drop {name}" を追加する。
impl Drop for DropLogger {
    fn drop(&mut self) {
        // TODO: self.log に "drop {name}" を追加する。
        // ※ ここだけ todo!() にしていないのは、Drop の中でパニックすると
        //   「パニック中の再パニック」でテスト全体が強制終了してしまうため。
    }
}
