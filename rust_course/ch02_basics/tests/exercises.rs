use ch02_basics::*;

#[test]
fn ex2_1_celsius_to_fahrenheit() {
    assert_eq!(celsius_to_fahrenheit(0.0), 32.0);
    assert_eq!(celsius_to_fahrenheit(100.0), 212.0);
    assert!((celsius_to_fahrenheit(-40.0) - (-40.0)).abs() < 1e-9);
}

#[test]
fn ex2_2_is_even() {
    assert!(is_even(0));
    assert!(is_even(4));
    assert!(!is_even(7));
    assert!(is_even(-2));
    assert!(!is_even(-3));
}

#[test]
fn ex2_3_max_of_three() {
    assert_eq!(max_of_three(1, 2, 3), 3);
    assert_eq!(max_of_three(3, 2, 1), 3);
    assert_eq!(max_of_three(2, 3, 1), 3);
    assert_eq!(max_of_three(-5, -2, -9), -2);
    assert_eq!(max_of_three(4, 4, 4), 4);
}

#[test]
fn ex2_4_grade() {
    assert_eq!(grade(100), 'A');
    assert_eq!(grade(90), 'A');
    assert_eq!(grade(89), 'B');
    assert_eq!(grade(75), 'C');
    assert_eq!(grade(60), 'D');
    assert_eq!(grade(59), 'F');
    assert_eq!(grade(0), 'F');
}

#[test]
fn ex2_5_sum_to() {
    assert_eq!(sum_to(0), 0);
    assert_eq!(sum_to(1), 1);
    assert_eq!(sum_to(10), 55);
    assert_eq!(sum_to(100), 5050);
}

#[test]
fn ex2_6_factorial() {
    assert_eq!(factorial(0), 1);
    assert_eq!(factorial(1), 1);
    assert_eq!(factorial(5), 120);
    assert_eq!(factorial(20), 2_432_902_008_176_640_000);
}

#[test]
fn ex2_7_fizzbuzz() {
    assert_eq!(fizzbuzz(1), "1");
    assert_eq!(fizzbuzz(3), "Fizz");
    assert_eq!(fizzbuzz(5), "Buzz");
    assert_eq!(fizzbuzz(15), "FizzBuzz");
    assert_eq!(fizzbuzz(30), "FizzBuzz");
    assert_eq!(fizzbuzz(98), "98");
}

#[test]
fn ex2_8_fibonacci() {
    assert_eq!(fibonacci(0), 0);
    assert_eq!(fibonacci(1), 1);
    assert_eq!(fibonacci(2), 1);
    assert_eq!(fibonacci(10), 55);
    assert_eq!(fibonacci(90), 2_880_067_194_370_816_120);
}
