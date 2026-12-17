// Урок 2: Секунды в часы

fn main() {
    let total = 7384;
    
    let mut hours = 0;
    let mut minutes = 0;
    let mut seconds = 0;
    hours = total/3600;
    minutes = (total - (hours*3600)) / 60;
    seconds = total - (hours*3600) - (minutes*60);

    println!("{hours} ч {minutes} мин {seconds} сек");
}
