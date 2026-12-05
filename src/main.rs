use std::fs;
mod day01;
mod day02;
mod day03;

fn main() {
    println!("Hello, world!");
    println!("{}", day01::run(&get_input(1)));
    println!("{}", day02::run(&get_input(2)));
    println!("{}", day03::run(&get_input(3)));
}

fn get_input(day:i32) -> String {
  fs::read_to_string(format!("input/day{:02}.txt", day)).unwrap().trim().to_string()
}
