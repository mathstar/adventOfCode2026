use std::fmt;
use std::collections::HashMap;
use std::collections::HashSet;

fn build_adjacencies(input:&str) -> HashMap<u32,HashSet<u32>> {
  let mut adjacencies:HashMap<u32,HashSet<u32>> = HashMap::new();
  for line in input.lines() {
    let mut split = line.split("-");
    let a:u32 = split.next().expect("empty line").parse().expect("invalid left side");
    let b = split.next().expect("no right side");
    let bs:Vec<u32> = b.split(",").map(|n| n.parse().expect("invalid right side")).collect();

    for n in bs {
      match adjacencies.get_mut(&a) {
        None => {adjacencies.insert(a, HashSet::from([n]));},
        Some(adj) => {adj.insert(n);}
      }
      match adjacencies.get_mut(&n) {
        None => {adjacencies.insert(n, HashSet::from([a]));},
        Some(adj) => {adj.insert(a);}
      }
    }
  }
  adjacencies
}

fn build_depth_map(start:u32, adjacencies:&HashMap<u32,HashSet<u32>>) -> HashMap<u32, u32> {
  let mut depth_map = HashMap::from([(start, 0)]);
  let mut step = 0;
  let mut nodes = Vec::from([start]);

  while !nodes.is_empty() {
    step += 1;
    let mut next_nodes:Vec<u32> = Vec::new();
    for node in &nodes {
      let adjs = adjacencies.get(node).expect("missing adjacencies");
      for adj in adjs {
        if !depth_map.contains_key(adj) {
          depth_map.insert(*adj, step);
          next_nodes.push(*adj);
        }
      }
    }
    nodes = next_nodes;
  }

  depth_map
}

fn find_corners(adjacencies:&HashMap<u32,HashSet<u32>>) -> Vec<u32> {
  adjacencies.iter().filter(|(_,v)| v.len() == 2).map(|(k,_)| *k).collect()
}

#[derive(PartialEq, Eq)]
struct Grid {
  coord_to_node: HashMap<(u32,u32), u32>,
  node_to_coord: HashMap<u32, (u32,u32)>
}
impl Grid {
  fn new() -> Self {
    Self { 
      coord_to_node: HashMap::new(), 
      node_to_coord: HashMap::new()
    }
  }

  fn insert(&mut self, x:u32, y:u32, n:u32) {
    self.coord_to_node.insert((x,y), n);
    self.node_to_coord.insert(n, (x,y));
  }

  fn get_by_coord(&self, coord:&(u32,u32)) -> Option<&u32> {
    self.coord_to_node.get(coord)
  }

  fn get_by_node(&self, n:&u32) -> Option<&(u32, u32)> {
    self.node_to_coord.get(n)
  }

  fn contains(&self, n:&u32) -> bool {
    self.node_to_coord.contains_key(n)
  }
}
impl fmt::Debug for Grid {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{:?}", self.coord_to_node)    
  }
}

fn build_grid(pivot:u32, dimension:u32, adjacencies:&HashMap<u32,HashSet<u32>>) -> Grid {
  let pivot_adjacencies = adjacencies.get(&pivot).expect("missing adjacencies");
  if pivot_adjacencies.len() != 2 {
    panic!("pivot is not a corner");
  }

  let mut grid = Grid::new();
  grid.insert(0, 0, pivot);
  grid.insert(1, 0, *pivot_adjacencies.iter().next().unwrap());

  // fill first two rows
  for x in 1..dimension {
    let prev_top_node = grid.get_by_coord(&(0,x-1)).unwrap();
    let prev_bottom_node = grid.get_by_coord(&(1,x-1)).unwrap();

    let top_adjacencies = adjacencies.get(prev_top_node).unwrap();
    let bottom_adjacencies = adjacencies.get(prev_bottom_node).unwrap();

    let next_top = top_adjacencies.iter().find(|n| !grid.contains(n)).unwrap();
    let next_top_adjacencies = adjacencies.get(next_top).unwrap();

    let next_bottom = bottom_adjacencies.iter().find(|n| next_top_adjacencies.contains(n) && !grid.contains(n)).unwrap();

    grid.insert(0, x, *next_top);
    grid.insert(1, x, *next_bottom);
  }

  // fill remaining rows
  for x in 2..dimension {
    let prev_row_start = grid.get_by_coord(&(x-1,0)).unwrap();
    let row_start = adjacencies.get(prev_row_start).unwrap().iter().find(|n| !grid.contains(n)).unwrap();
    grid.insert(x, 0, *row_start);

    for y in 1..dimension {
      let above = grid.get_by_coord(&(x-1,y)).unwrap();
      let left = grid.get_by_coord(&(x,y-1)).unwrap();
      let above_adjacencies = adjacencies.get(above).unwrap();
      let left_adjacencies = adjacencies.get(left).unwrap();

      let node = left_adjacencies.iter().find(|n| above_adjacencies.contains(n) && !grid.contains(n)).unwrap();
      grid.insert(x, y, *node);
    }
  }

  grid
} 

pub fn run(input:&str) -> String {
  let adjacencies = build_adjacencies(input);
  let corners = find_corners(&adjacencies);
  let depth_maps:Vec<_> = corners.iter().map(|c| build_depth_map(*c, &adjacencies)).collect();

  let mut center:Option<u32> = None;
  for node in adjacencies.keys() {
    let depth = depth_maps[0].get(node);
    if depth_maps.iter().all(|dm| dm.get(node) == depth) {
      center = Some(*node);
    }
  }

  let grid = build_grid(*corners.iter().next().unwrap(), adjacencies.keys().count().isqrt() as u32, &adjacencies);

  format!("{:?}", center.expect("failed to find center"))
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn case_1() {
    let result = run("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3");
    let mut lines = result.lines();
    assert_eq!(Some("6"), lines.next());
  }

  #[test]
  fn test_build_adjacencies() {
    let result = build_adjacencies("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3");
    assert_eq!(Some(&HashSet::from([1,9])), result.get(&4));
    assert_eq!(Some(&HashSet::from([4,6,2])), result.get(&9));
    assert_eq!(Some(&HashSet::from([9,5])), result.get(&2));
    assert_eq!(Some(&HashSet::from([4,6,3])), result.get(&1));
    assert_eq!(Some(&HashSet::from([1,9,5,8])), result.get(&6));
    assert_eq!(Some(&HashSet::from([2,6,7])), result.get(&5));
    assert_eq!(Some(&HashSet::from([1,8])), result.get(&3));
    assert_eq!(Some(&HashSet::from([3,6,7])), result.get(&8));
    assert_eq!(Some(&HashSet::from([8,5])), result.get(&7));
  }

  #[test]
  fn test_build_depth_map() {
    let result = build_depth_map(4, &build_adjacencies("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"));
    assert_eq!(HashMap::from([
      (4,0),
      (1,1),
      (9,1),
      (3,2),
      (6,2),
      (2,2),
      (8,3),
      (5,3),
      (7,4)
    ]), result);
  }

  #[test]
  fn test_find_corners() {
    let result = find_corners(&build_adjacencies("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"));
    assert_eq!(HashSet::from([4,2,3,7]), HashSet::from_iter(result));
  }

  #[test]
  fn test_build_grid() {
    let result = build_grid(4, 3, &build_adjacencies("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"));

    let mut grid1 = Grid::new();
    grid1.insert(0, 0, 4);
    grid1.insert(0, 1, 9);
    grid1.insert(0, 2, 2);
    grid1.insert(1, 0, 1);
    grid1.insert(1, 1, 6);
    grid1.insert(1, 2, 5);
    grid1.insert(2, 0, 3);
    grid1.insert(2, 1, 8);
    grid1.insert(2, 2, 7);

    let mut grid2 = Grid::new();
    grid2.insert(0, 0, 4);
    grid2.insert(0, 1, 1);
    grid2.insert(0, 2, 3);
    grid2.insert(1, 0, 9);
    grid2.insert(1, 1, 6);
    grid2.insert(1, 2, 8);
    grid2.insert(2, 0, 2);
    grid2.insert(2, 1, 5);
    grid2.insert(2, 2, 7);

    assert!(result == grid1 || result == grid2);
  }
}
