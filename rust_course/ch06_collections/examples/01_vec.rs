// 実行: cargo run -p ch06_collections --example 01_vec
fn main() {
    // 作り方
    let mut v: Vec<i32> = Vec::new();
    v.push(10);
    v.push(20);
    v.push(30);
    let w = vec![1, 2, 3]; // vec! マクロ
    println!("v = {:?}, w = {:?}, 長さ = {}", v, w, v.len());

    // 要素へのアクセス
    let second = v[1]; // 範囲外なら panic
    println!("v[1] = {second}");
    match v.get(10) {
        // 範囲外でも Option で安全
        Some(x) => println!("v[10] = {x}"),
        None => println!("v[10] は存在しない"),
    }

    // 走査
    for x in &v {
        print!("{x} ");
    }
    println!();

    // 書き換えながら走査
    for x in &mut v {
        *x *= 2; // * で参照の先の値を書き換える
    }
    println!("2倍: {:?}", v);

    // 削除・その他
    let last = v.pop(); // Option<i32>
    println!("pop: {:?}, 残り: {:?}", last, v);
    v.insert(0, 5);
    v.remove(1);
    println!("insert/remove 後: {:?}", v);
    println!("contains(&40)? {}", v.contains(&40));

    // ソート
    let mut nums = vec![5, 3, 8, 1];
    nums.sort();
    println!("sort: {:?}", nums);
    nums.sort_by(|a, b| b.cmp(a));
    println!("降順: {:?}", nums);

    // スライス: Vec の一部を借用
    let slice: &[i32] = &nums[1..3];
    println!("スライス [1..3]: {:?}", slice);
}
