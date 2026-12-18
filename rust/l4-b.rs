// Урок 4: Надёжный ли пароль

fn is_strong(len: u32, has_digit: bool, has_upper: bool, is_common: bool) -> bool {
    if is_common == false && len >= 20 {true} else if len >= 12 && has_digit && has_upper && is_common == false {true} else {false} 

}

fn main() {
    println!("{}", is_strong(12, true, true, false)); // должно быть true
}
