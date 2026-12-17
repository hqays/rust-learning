// Урок 3: Время загрузки

fn to_megabits(megabytes: u32) -> u32 {
    megabytes * 8
}

fn div_up(a: u32, b: u32) -> u32 {
    (a + b - 1) / b
}

fn download_seconds(size_mb: u32, speed_mbit: u32) -> u32 {
    div_up(to_megabits(size_mb), speed_mbit)
}

fn main() {
    println!("{}", download_seconds(10, 30)); // должно быть 3
}
