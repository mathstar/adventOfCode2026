use std::collections::HashMap;

pub fn run(input:&str) -> String {
  let mut counts = HashMap::new();

  for l in input.lines() {
    let v:i32 = l.parse().unwrap();
    match counts.get_mut(&v) {
      Some(x) => *x = *x + 1,
      _ => {counts.insert(v, 1);}
    }
  }
  
  let mut keys:Vec<i32> = counts.keys().cloned().collect();
  keys.sort_by(|a, b| counts[b].cmp(&counts[a]));

  let part_1 = keys[0] * keys[1] * keys[2];
  let mut rev_iter = keys.iter().rev();
  let part_2 = rev_iter.next().unwrap() * rev_iter.next().unwrap() * rev_iter.next().unwrap();
  format!("{:?}\n{:?}", part_1, part_2)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test() {
    let result = run("57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76");
    let mut lines = result.lines();
    assert_eq!(Some("186276"), lines.next());
    assert_eq!(Some("193050"), lines.next());
  }
}
