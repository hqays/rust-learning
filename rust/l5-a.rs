// Урок 5: Сумма чётных

fn sum_even(n: u32) -> u32 {
    let mut sum = 0;
    for i in 1..=n {
        if i % 2 == 0 { sum += i; }
    }
    sum
}

fn main() {
    println!("{}", sum_even(6)); // должно быть 12
}
