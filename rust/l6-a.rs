// Урок 6: Верни мой логин

fn length(text: &String) -> usize {
    text.len()
}

fn main() {
    let login = &String::from("admin");
    let size = length(login);
    println!("{login}: {size}");
}
