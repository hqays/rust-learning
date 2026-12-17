// Урок 3: Размер пакета

fn packet_size(header: u32, body: u32) -> u32 {
    header + body
}

fn main() {
    println!("{}", packet_size(20, 100)); // должно быть 120
}
