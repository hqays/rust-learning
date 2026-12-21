// Урок 6: Спрячь пароль

fn mask(password: &mut String) {
    *password = "*".repeat(password.chars().count()); 
}

fn main() {
    let mut password = String::from("qwerty");
    mask(&mut password);
    println!("{password}"); // должно быть ******
}
