use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

#[derive(Debug)]
enum Button {
  Num(u32),
  Mult(u32),
  Div(u32),
  Swap(u32, u32),
  Oct,
  Bksp
}

fn parse_button(txt:&str) -> Button {
  let inner = &txt[1..txt.len()-1];
  if let Ok(n) = inner.parse() {
     Button::Num(n)
  } else if inner.starts_with("*") && let Ok(n) = inner[1..inner.len()].parse() {
     Button::Mult(n)
  } else if inner.starts_with("/") && let Ok(n) = inner[1..inner.len()].parse() {
     Button::Div(n)
  } else if let mut parts = inner.split("->") && let Some(x) = parts.next() && let Some(y) = parts.next() && let Ok(a) = x.parse() && let Ok(b) = y.parse() {
     Button::Swap(a,b)
  } else if inner == "oct" {
     Button::Oct
  } else if inner == "bksp" {
     Button::Bksp
  } else {
    panic!("Invalid button")
  }
}

fn apply_button(base:&u32, button:&Button) -> u32 {
  let result = match *button {
    Button::Num(n) => base * 10 + n,
    Button::Mult(n) => base * n,
    Button::Div(n) => base / n,
    Button::Swap(a,b) => {
      let s = base.to_string();
      let ac = a.to_string().chars().next().unwrap();
      let bc = b.to_string().chars().next().unwrap();
      let swapped = s.chars().map(|sc| if sc == ac { bc } else {sc}).collect::<String>();
      swapped.parse().unwrap()
    }
    Button::Oct => {
      format!("{:o}", base).parse().unwrap()
    }
    Button::Bksp => base / 10
  };
  if result > 9999 {
    *base
  } else {
    result
  }
}

pub fn run(input:&str) -> String {
  let buttons:Vec<_> = input.split(" ").map(parse_button).collect();

  let mut visited = HashMap::new();
  visited.insert(0,0);
  let mut short_visited = HashSet::new();
  short_visited.insert(0);
  let mut queue = VecDeque::new();
  queue.push_back((0,0));

  while let Some((num,count)) = queue.pop_front() {
    let next_count = count + 1;
    for button in &buttons {
      let n = apply_button(&num, button);
      let v = visited.get(&n);
      if let Some(a) = v && *a < next_count {
        continue;
      }
      if next_count <= 3 {
        short_visited.insert(n);
      }
      visited.insert(n, next_count);
      queue.push_back((n, next_count));
    }
  }

  format!("{}\n{}", short_visited.into_iter().sum::<u32>(), visited.keys().sum::<u32>())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn case_1() {
    let result = run("[9] [*9] [/2] [1->9] [oct] [bksp]");
    let mut lines = result.lines();
    assert_eq!(Some("4268"), lines.next());
    assert_eq!(Some("35332647"), lines.next());
  }

  #[test]
  fn num_button() {
    let button = parse_button("[4]");
    assert_eq!(4, apply_button(&0, &button));
    assert_eq!(24, apply_button(&2, &button));
  }

  #[test]
  fn mult_button() {
    let button = parse_button("[*11]");
    assert_eq!(1353, apply_button(&123, &button));
  }

  #[test]
  fn div_button() {
    let button = parse_button("[/7]");
    assert_eq!(2, apply_button(&16, &button));
  }

  #[test]
  fn swap_button() {
    let button = parse_button("[1->8]");
    assert_eq!(808, apply_button(&101, &button));
  }

  #[test]
  fn oct_button() {
    let button = parse_button("[oct]");
    assert_eq!(173, apply_button(&123, &button));
  }

  #[test]
  fn bksp_button() {
    let button = parse_button("[bksp]");
    assert_eq!(2, apply_button(&26, &button));
    assert_eq!(0, apply_button(&2, &button));
    assert_eq!(0, apply_button(&0, &button));
  }
}
