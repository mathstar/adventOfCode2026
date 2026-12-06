use std::fs;
mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;

fn main() {
  println!("{}", day01::run(&get_input(1)));
  println!("{}", day02::run(&get_input(2)));
  println!("{}", day03::run(&get_input(3)));
  println!("{}", day04::run(&get_input(4)));
  println!("{}", day05::run(&get_input(5)));
  println!("{}", day06::run(&get_input(6)));
}

fn get_input(day:i32) -> String {
  fs::read_to_string(format!("input/day{:02}.txt", day)).unwrap().trim().to_string()
}
