// Урок 7: Отчёт сканера

fn count_open(report: &str) -> usize {
    let mut gg = 0;
    for i in report.split_whitespace(){
        if i.ends_with(":open") {gg += 1} else {}
    
    }
    gg
}

fn main() {
    println!("{}", count_open("22:open 80:closed 443:open")); // должно быть 2
}
