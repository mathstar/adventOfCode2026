pub fn run(input:&str) -> String {
  fn all_compatible(line:&str, indexes:&Vec<usize>) -> bool {
    let mut fixed_char:Option<char> = None;
    let chars:Vec<char> = line.chars().collect();
    for i in indexes {
      let c = chars[*i];
      if c != '?' && Some(c) != fixed_char {
        if fixed_char == None {
          fixed_char = Some(c);
        } else {
          return false;
        }
      }
    }
    true
  }

  fn compute_instruction_count(line:&str) -> usize {
    'l: for size in 1..line.len()+1 {
      let mut indexes = Vec::new();
      for i in (0..line.len()).step_by(size) {
        indexes.push(i);
      }

      while indexes.len() > 0 && indexes[0] < size {
        if !all_compatible(&line, &indexes) {
          continue 'l;
        }
        for i in &mut indexes {
          *i += 1;
        }
        indexes.pop_if(|&mut i| i >= line.len());
      }
      return size;
    }
    panic!("Failed to produce instruction count");
  }

  let mut instruction_count = 0;
  let full_barcode = input.chars().filter(|c| *c != '\n').collect::<String>();
  for line in input.lines() {
    instruction_count += compute_instruction_count(line);
  }
  format!("{}\n{}", instruction_count, compute_instruction_count(full_barcode.as_str()))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn case_1() {
    let result = run("o??v???y");
    let mut lines = result.lines();
    assert_eq!(Some("5"), lines.next());
  }

  #[test]
  fn case_2() {
    let result = run("??bg?v??");
    let mut lines = result.lines();
    assert_eq!(Some("4"), lines.next());
  }

  #[test]
  fn case_3() {
    let result = run("??b?????");
    let mut lines = result.lines();
    assert_eq!(Some("1"), lines.next());
  }

  #[test]
  fn case_4() {
    let result = run("rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???");
    let mut lines = result.lines();
    assert_eq!(Some("16"), lines.next());
  }

  #[test]
  fn case_5() {
    let result = run("roggo");
    let mut lines = result.lines();
    assert_eq!(Some("5"), lines.next());
  }

  #[test]
  fn case_6() {
    let result = run("rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r");
    let mut lines = result.lines();
    assert_eq!(Some("16"), lines.nth(1));
  }
}
