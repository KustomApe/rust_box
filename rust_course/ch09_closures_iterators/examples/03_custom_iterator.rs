// 実行: cargo run -p ch09_closures_iterators --example 03_custom_iterator

// Iterator トレイトは next() を実装するだけで、map/filter/sum など全部が使えるようになる
struct Countdown {
    n: u32,
}

impl Iterator for Countdown {
    type Item = u32; // 何を返すか（関連型）

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            None // 終わり
        } else {
            let current = self.n;
            self.n -= 1;
            Some(current)
        }
    }
}

fn main() {
    for x in (Countdown { n: 3 }) {
        println!("{x}...");
    }
    println!("発射!");

    let total: u32 = Countdown { n: 10 }.filter(|x| x % 3 == 0).sum();
    println!("10以下の3の倍数の和 = {total}");

    // 自分でnext()を呼ぶとき
    let mut it = Countdown { n: 2 };
    println!("{:?} {:?} {:?}", it.next(), it.next(), it.next());

    // std::iter::from_fn で、構造体を作らずにイテレータを作ることもできる
    let mut count = 0;
    let evens = std::iter::from_fn(|| {
        count += 2;
        if count <= 10 { Some(count) } else { None }
    });
    println!("{:?}", evens.collect::<Vec<_>>());
}
