// 実行: cargo run -p ch09_closures_iterators --example 02_iterators

fn main() {
    let v = vec![1, 2, 3, 4, 5, 6];

    // iter() は &T, iter_mut() は &mut T, into_iter() は T を返す
    let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
    println!("map:      {doubled:?}");

    let evens: Vec<&i32> = v.iter().filter(|x| *x % 2 == 0).collect();
    println!("filter:   {evens:?}");

    let sum: i32 = v.iter().sum();
    println!("sum:      {sum}");

    // イテレータは「怠惰」: collect や sum などを呼ぶまで何も実行されない
    let total: i32 = v
        .iter()
        .filter(|&&x| x > 2)
        .map(|x| x * 10)
        .take(2)
        .sum();
    println!("chain:    {total}"); // 30 + 40

    for (i, x) in v.iter().enumerate() {
        if i < 2 {
            println!("enumerate: v[{i}] = {x}");
        }
    }

    let names = ["Alice", "Bob"];
    let ages = [30, 25];
    let pairs: Vec<_> = names.iter().zip(ages.iter()).collect();
    println!("zip:      {pairs:?}");

    println!("any > 5:  {}", v.iter().any(|&x| x > 5));
    println!("all > 0:  {}", v.iter().all(|&x| x > 0));
    println!("find:     {:?}", v.iter().find(|&&x| x > 3));
    println!("position: {:?}", v.iter().position(|&x| x == 4));
    println!("max:      {:?}", v.iter().max());
    println!("fold:     {}", v.iter().fold(1, |acc, x| acc * x)); // 階乗

    // 文字列にも
    let words: Vec<String> = "rust is fun".split(' ').map(|w| w.to_uppercase()).collect();
    println!("words:    {}", words.join("-"));

    // 範囲もイテレータ
    let squares: Vec<u32> = (1..=5).map(|n| n * n).collect();
    println!("squares:  {squares:?}");
    println!("rev:      {:?}", (1..4).rev().collect::<Vec<_>>());
}
