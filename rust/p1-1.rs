// Практика, Числа и циклы: Физз и базз

fn fizz(n: u32) -> &'static str {
    if (n % 3 == 0) && (n % 5 == 0) {"fizzbuzz"} 
    else if n % 3 == 0 {"fizz"} 
    else if (n % 5 == 0) {"buzz"} 
    else {"-"}
}

fn main() {
    for n in 1..=15 {
        println!("{n}: {}", fizz(n));
    }
}
