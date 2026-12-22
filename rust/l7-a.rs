// Урок 7: Самый большой порт

fn max_port(ports: &[u16]) -> u16 {
    let mut best = 0;
    for port in &*ports{
        if *port > best {best = *port} 
    }
    best
}

fn main() {
    println!("{}", max_port(&[22, 8080, 443])); // должно быть 8080
}
