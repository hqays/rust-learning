// Урок 4: Уровень доступа

fn access(level: u32) -> &'static str {
    if level >= 5 {"админ"} else if level >= 1 && level <=4 {"пользователь"} else {"гость"}
}

fn main() {
    println!("{}", access(3)); // должно быть: пользователь
}
