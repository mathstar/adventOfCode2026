pub fn run(input:&str) -> String {
  fn ordinal(instruction:char) -> i32 {
    match instruction {
      'r' => 0,
      'o' => 1,
      'y' => 2,
      'g' => 3,
      'b' => 4,
      'v' => 5,
      _ => panic!("invalid instruction")
    }
  }
  fn optimize_order(instruction:char) -> i32 {
    if ordinal(instruction) > 0 { 6 - ordinal(instruction) } else { 0 }
  }

  let program = input.lines().next().unwrap();
  let mut pos = 0;
  for c in program.chars() {
    let mut inc = ordinal(c) - pos % 6;
    if inc < 1 {
      inc += 6;
    }
    pos += inc;
  }

  let mut opt_pos = 0;
  let mut optimized:Vec<char> = program.chars().collect();
  optimized.sort_by(|a, b| optimize_order(*a).cmp(&optimize_order(*b)));
  for c in optimized {
   let mut inc = ordinal(c) - opt_pos % 6;
    if inc < 1 {
      inc += 6;
    }
    opt_pos += inc;
  }

  format!("{}\n{}", pos, opt_pos)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn case_p1_0() {
    case_p1("obbvb", "16");
  }

  #[test]
  fn case_p1_1() {
    case_p1("roygbv", "11");
  }

  #[test]
  fn case_p1_2() {
    case_p1("vbgyor", "30");
  }

  #[test]
  fn case_p1_3() {
    case_p1("vvvvvv", "35");
  }

  #[test]
  fn case_p2_0() {
    case_p2("rybryb", "32");
  }

  #[test]
  fn case_p2_1() {
    case_p2("vrvbvg", "33");
  }

  #[test]
  fn case_p2_2() {
    case_p2("groovyyoyo", "55");
  }

  #[test]
  fn case_p2_3() {
    case_p2("roygbvroygbvroygbv", "103");
  }

  fn case_p1(input:&str, part1:&str) {
    let result = run(input);
    let mut lines = result.lines();
    assert_eq!(Some(part1), lines.next());
  }

  fn case_p2(input:&str, part2:&str) {
    let result = run(input);
    let mut lines = result.lines();
    assert_eq!(Some(part2), lines.nth(1));
  }

}
