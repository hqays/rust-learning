// Проект, Компьютер угадывает число: Подсказка

fn hint(secret: u32, guess: u32) -> &'static str {
    if secret == guess {"угадал"} else if secret > guess {"больше"} else {"меньше"} 
}

fn main() {
    println!("{}", hint(50, 30)); // должно быть: больше
}
