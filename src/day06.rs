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
}
