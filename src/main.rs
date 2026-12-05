use std::fs;
mod day01;

fn main() {
    println!("Hello, world!");
    println!("{}", day01::run(&get_input(1)));
}

fn get_input(day:i32) -> String {
  fs::read_to_string(format!("input/day{:02}.txt", day)).unwrap().lines().filter(|l| !l.is_empty()).map(|l| format!("{}\n", l)).collect()
}
