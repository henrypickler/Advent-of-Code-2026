use std::{collections::{HashMap, HashSet, VecDeque}, fs};
use log::debug;
use regex::Regex;

#[derive(Debug)]
struct Node {
    id: u32,
    neighbors: Vec<u32>
}

impl Node {
    fn new(id: u32) -> Self {
        Node {
            id,
            neighbors: Vec::new()
        }
    }

    fn edge(&mut self, other: &mut Node) {
        self.neighbors.push(other.id);
        other.neighbors.push(self.id);
    }
}


fn node_distance_bfs(nodes: &HashMap<u32, Node>, start: u32) -> HashMap<u32, u32> {
    let mut queue: VecDeque<u32> = VecDeque::new();
    let mut distances: HashMap<u32, u32> = HashMap::new();
    distances.insert(start, 0);
    queue.push_back(start);

    let mut d = 1;
    while let Some(val) = queue.pop_front() {
        let node = nodes.get(&val).expect("Unreachable");
        
        for &neighbor in node.neighbors.iter() {
            if !distances.contains_key(&neighbor) {
                distances.insert(neighbor, d);
                queue.push_back(neighbor);
            }
        }
        d += 1;
    };

    distances
}


fn solve() -> String {
    let path = "Day 6/P1/input.txt";
    let data = fs::read_to_string(path).expect("Expected file");

    // I think the approach can be done as follows (assuming a multiple of 2 sized grid):
    // 1. Build the graph
    // 2. Identify the corners. Easy! They have two neighbors.
    // 3. Then we can find out the distance of each node to each corner (at least 3!)
    // 4. We then find the summed minimum squared distance to all corners and that's the center

    let mut nodes: HashMap<u32, Node> = HashMap::new();
    let numbers_regex = Regex::new(r"\d+").unwrap();

    // First we build the graph
    for line in data.lines() {
        let mut line_ids = numbers_regex
            .find_iter(line)
            .map(|x| x.as_str().parse::<u32>().expect("Expected number"));
        debug!("{line}");
        let main_id = line_ids.next().expect("Got an empty line");
        for node_id in line_ids {
            nodes.entry(node_id)
                .and_modify(
                    |node|
                    node.neighbors.push(main_id)
                )
                .or_insert_with(
                    ||
                    Node {
                        id: node_id,
                        neighbors: vec![main_id]
                    }
                );
            nodes.entry(main_id)
                .and_modify(
                    |node|
                    node.neighbors.push(node_id)
                )
                .or_insert_with(
                    ||
                    Node {
                        id: main_id,
                        neighbors: vec![node_id]
                    }
                );

        }
    }

    // Then we can find the corners
    let mut corners: Vec<u32> = Vec::new();
    for (&id, node) in nodes.iter() {
        if node.neighbors.len() == 2{
            corners.push(id);
        }
        debug!("{node:?}");
    }

    debug!("{corners:?}");

    // Now we can do BFS to find the distances
    let mut distances: HashMap<u32, u32> = HashMap::new();
    for corner in corners {
        let corner_distances = node_distance_bfs(&nodes, corner);
        
        for (key, distance) in corner_distances {
            let dist_squared = distance*distance;
            distances.entry(key)
                .and_modify(|x| { *x += dist_squared })
                .or_insert(dist_squared);
        }
    };

    let center = distances.iter().min_by_key(|&(key, val)| val).expect("At least one node!");
    debug!("{distances:?} {center:?}");


    center.1.to_string()
}

fn main() {
    env_logger::init();

    let answer = solve();
    println!("{answer}");
}
