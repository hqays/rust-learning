// Урок 5: Сумма цифр

fn digit_sum(number: u32) -> u32 {
    let mut n = number;
    let mut sum = 0;
    while n != 0 {
        sum += n%10;
        n = n / 10;
    }
    sum
}

fn main() {
    println!("{}", digit_sum(4725)); // должно быть 18
}
