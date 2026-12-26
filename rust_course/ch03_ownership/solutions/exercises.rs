// 第3章 模範解答

pub fn byte_len(s: &String) -> usize {
    s.len() // 参照でもメソッドはそのまま呼べる（自動参照外し）
}

pub fn add_exclamation(s: &mut String) {
    s.push('!');
}

pub fn shout(s: String) -> String {
    s.to_uppercase()
    // ここで s のスコープが終わり、元の String は解放される
}

pub fn sum(nums: &[i32]) -> i32 {
    let mut total = 0;
    for n in nums {
        total += n; // n は &i32。i32 += &i32 は標準で用意されている
    }
    total
}

pub fn double_all(nums: &mut [i32]) {
    for x in nums.iter_mut() {
        *x *= 2; // *x で参照先の値を書き換える
    }
}

pub fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(i) => &s[..i],
        None => s,
    }
}

pub fn longest_word(s: &str) -> &str {
    let mut longest = "";
    for word in s.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

pub fn split_half(nums: &[i32]) -> (&[i32], &[i32]) {
    let mid = nums.len() / 2;
    (&nums[..mid], &nums[mid..])
    // 標準ライブラリの nums.split_at(mid) でも同じ
}
