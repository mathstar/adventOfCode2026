pub fn run(input:&str) -> String {
  #[derive(Debug, PartialEq, Eq, Clone)]
  enum Tile {
    Tree,
    Blank
  }

  fn parse_tile(c:char) -> Tile {
    match c {
      '#' => Tile::Tree,
      '.' => Tile::Blank,
      _ => panic!("Invalid tile")
    }
  }

  let grid:Vec<Vec<Tile>> = input.lines().map(|line| line.chars().map(parse_tile).collect()).collect();

  let mut squares = 0;
  let mut rot_squares = 0;
  for (i, line) in grid.clone().into_iter().enumerate() {
    for (j, tile) in line.clone().into_iter().enumerate() {
      if tile == Tile::Tree {
        for n in (j+1)..line.len() {
          for m in 0..(i+1) {
            if grid[m][n] == Tile::Tree {
              let x_diff = i - m;
              let y_diff = n - j;

              let x_1 = i + y_diff;
              let y_1 = j + x_diff;
              let x_2 = i + y_diff - x_diff;
              let y_2 = j + x_diff + y_diff;

              if x_1 < grid.len() && x_2 < grid.len() && y_1 < line.len() && y_2 < line.len() &&
                  grid[x_1][y_1] == Tile::Tree && grid[x_2][y_2] == Tile::Tree {
                rot_squares += 1;

                if x_diff == 0 {
                  squares += 1;
                }
              }
            }
          }
        }
      }
    }
  }

  format!("{}\n{}", squares, rot_squares)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn case_p1_1() {
    let result = run("#.###
.##.#
##.##
.#.#.
.##.#");
    let mut lines = result.lines();
    assert_eq!(Some("1"), lines.next());
  }

  #[test]
  fn case_p1_2() {
    let result = run("#...#..
.......
..#...#
.......
#...#..
.......
..#...#");
    let mut lines = result.lines();
    assert_eq!(Some("2"), lines.next());
  }

  #[test]
  fn case_p1_3() {
    let result = run("#.#.#
.....
#.#.#
.....
#.#.#");
    let mut lines = result.lines();
    assert_eq!(Some("5"), lines.next());
  }

  #[test]
  fn case_p1_4() {
    let result = run("#####
#####
#####
#####
#####");
    let mut lines = result.lines();
    assert_eq!(Some("30"), lines.next());
  }

  #[test]
  fn case_p2_1() {
    let result = run("....#..
.......
#......
.......
......#
.......
..#....");
    let mut lines = result.lines();
    assert_eq!(Some("1"), lines.nth(1));
  }

  #[test]
  fn case_p2_2() {
    let result = run("..#....
....#..
.#....#
...#...
#....#.
..#....
....#..");
    let mut lines = result.lines();
    assert_eq!(Some("6"), lines.nth(1));
  }

  #[test]
  fn case_p2_3() {
    let result = run("#######
#######
#######
#######
#######
#######
#######");
    let mut lines = result.lines();
    assert_eq!(Some("196"), lines.nth(1));
  }
}
