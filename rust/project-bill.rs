// Проект, Делим счёт в кафе: Итог на человека

fn tip(total: u32, percent: u32) -> u32 {
    total * percent / 100
}

fn share(total: u32, people: u32) -> u32 {
     if (total % people) != 0 {(total / people) + 1} else {total / people}
}

fn per_person(total: u32, percent: u32, people: u32) -> u32 {
    (tip(total, percent) / people) + share(total, people)
}

fn main() {
    println!("{}", per_person(1000, 10, 4));
}
