use ch12_concurrency::*;

#[test]
fn ex12_1_squares_in_threads() {
    assert_eq!(squares_in_threads(5), vec![0, 1, 4, 9, 16]);
    assert_eq!(squares_in_threads(0), Vec::<usize>::new());
}

#[test]
fn ex12_2_parallel_sum() {
    let data: Vec<i64> = (1..=1000).collect();
    assert_eq!(parallel_sum(data.clone(), 1), 500500);
    assert_eq!(parallel_sum(data.clone(), 4), 500500);
    assert_eq!(parallel_sum(data, 7), 500500);
    assert_eq!(parallel_sum(vec![1, 2], 8), 3); // スレッド数 > 要素数
    assert_eq!(parallel_sum(vec![], 3), 0);
}

#[test]
fn ex12_3_collect_messages() {
    assert_eq!(collect_messages(2, 2), vec!["p0-0", "p0-1", "p1-0", "p1-1"]);
    assert_eq!(collect_messages(4, 25).len(), 100);
    assert_eq!(collect_messages(0, 5), Vec::<String>::new());
}

#[test]
fn ex12_4_concurrent_counter() {
    assert_eq!(concurrent_counter(8, 1000), 8000);
    assert_eq!(concurrent_counter(1, 0), 0);
}

#[test]
fn ex12_5_max_per_chunk() {
    assert_eq!(max_per_chunk(&[3, 1, 4, 1, 5, 9, 2], 3), vec![4, 9, 2]);
    assert_eq!(max_per_chunk(&[-5, -2], 1), vec![-5, -2]);
    assert_eq!(max_per_chunk(&[], 3), Vec::<i32>::new());
}

#[test]
fn ex12_6_pipeline() {
    assert_eq!(pipeline(vec![1, 2, 3]), vec![3, 5, 7]);
    let big: Vec<i32> = (0..500).collect();
    let expected: Vec<i32> = big.iter().map(|v| v * 2 + 1).collect();
    assert_eq!(pipeline(big), expected);
    assert_eq!(pipeline(vec![]), Vec::<i32>::new());
}
