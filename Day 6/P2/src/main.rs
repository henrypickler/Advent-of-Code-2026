use std::{collections::{HashMap, HashSet, VecDeque}, fs};
use log::debug;
use regex::Regex;

#[derive(Hash, Copy, Clone, Debug, PartialEq, Eq)]
enum Direction {
    Up,
    Left,
    Down,
    Right
}

impl Direction {
    fn all() -> [Direction; 4] {
        [Direction::Up, Direction::Left, Direction::Down, Direction::Right]
    }

    fn vertical() -> [Direction; 2] {
        [Direction::Up, Direction::Down]
    }

    fn horizontal() -> [Direction; 2] {
        [Direction::Left, Direction::Right]
    }

    fn is_vertical(&self) -> bool {
        Direction::vertical().contains(&self)
    }
    fn is_horizontal(&self) -> bool {
        Direction::horizontal().contains(&self)
    }

    fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Left => Direction::Right,
            Direction::Down => Direction::Up,
            Direction::Right => Direction::Left,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Default)]
enum Neighbor {
    Node(u32),
    Wall,
    #[default]
    Undefined
}

#[derive(Debug)]
struct Node {
    id: u32,
    neighbors: HashSet<u32>,
    positioned_neighbors: HashMap<Direction, Neighbor>,
}

impl Node {
    fn new_with_neighbors(id: u32, neighbors: HashSet<u32>) -> Self {
        let mut positioned_neighbors = HashMap::new();
        for dir in Direction::all() {
            positioned_neighbors.insert(dir, Neighbor::Undefined);
        }
        Node {
            id,
            neighbors,
            positioned_neighbors: positioned_neighbors,
        }
    }

    fn is_corner(&self) -> bool {
        self.neighbors.len() == 2
    }

    fn knows_all(&self) -> bool {
        self.positioned_neighbors.iter().all(
            |(_, &x)| x != Neighbor::Undefined
        )
    }

    fn neighbors(&self) -> Vec<Neighbor> {
        self.positioned_neighbors
            .values()
            .filter(|&&x| x != Neighbor::Wall)
            .copied()
            .collect()
    }

    fn known_neighbors(&self) -> Vec<u32> {
        self.neighbors()
            .into_iter()
            .filter_map(|x| match x {
                    Neighbor::Node(id) => Some(id),
                    _ => None,
                }
            )
            .collect()
    }

    fn find_positioned_neighbor(&self, id: u32) -> Option<Direction> {
        for (&dir, &neighbor) in &self.positioned_neighbors {
            if let Neighbor::Node(other_id) = neighbor && other_id == id {
                return Some(dir)
            }   
        }
        None
    }

    fn unknown_neighbors(&self) -> Vec<u32> {
        let known: Vec<u32> = self.known_neighbors();
        self.neighbors.iter().filter(|&x| !known.contains(x)).copied().collect()
    }

    fn matching_neighbors(&self, other: &Node) -> HashSet<u32> {
        self.neighbors.intersection(&other.neighbors).copied().collect()
    }

    /*
    fn assign_colinear(positioned: Node, center: &mut Node, unpositioned: &mut Node) {
        if center.left.unwrap_or(u32::MAX) == positioned.id {
            unpositioned.left = Some(center.id);
            center.right = Some(unpositioned.id);
        }
        if center.right.unwrap_or(u32::MAX) == positioned.id {
            unpositioned.right = Some(center.id);
            center.left = Some(unpositioned.id);
        }
        if center.up.unwrap_or(u32::MAX) == positioned.id {
            unpositioned.up = Some(center.id);
            center.down = Some(unpositioned.id);
        }
        if center.down.unwrap_or(u32::MAX) == positioned.id {
            unpositioned.down = Some(center.id);
            center.up = Some(unpositioned.id);
        }
    }

    fn assign_orthogonal(positioned: Node, center: &mut Node, unpositioned: &mut Node, other: &mut Node) {
        if positioned.up.unwrap_or(u32::MAX) == other.id {
            unpositioned.down = Some(center.id);
            center.up = Some(unpositioned.id);
            if center.right.unwrap_or(u32::MAX) == positioned.id {
                unpositioned.right = Some(other.id);
                other.left = Some(unpositioned.id);
            } else {
                other.right = Some(unpositioned.id);
                unpositioned.left = Some(other.id);
            }
        }
        if positioned.left.unwrap_or(u32::MAX) == other.id {
            unpositioned.right = Some(center.id);
            center.left = Some(unpositioned.id);
            if center.right.unwrap_or(u32::MAX) == positioned.id {
                unpositioned.right = Some(other.id);
                other.left = Some(unpositioned.id);
            } else {
                other.right = Some(unpositioned.id);
                unpositioned.left = Some(other.id);
            }
        }
        if positioned.up.unwrap_or(u32::MAX) == other.id {
            unpositioned.down = Some(center.id);
            center.up = Some(unpositioned.id);
            if center.right.unwrap_or(u32::MAX) == positioned.id {
                unpositioned.right = Some(other.id);
                other.left = Some(unpositioned.id);
            } else {
                other.right = Some(unpositioned.id);
                unpositioned.left = Some(other.id);
            }
        }
        if positioned.up.unwrap_or(u32::MAX) == other.id {
            unpositioned.down = Some(center.id);
            center.up = Some(unpositioned.id);
            if center.right.unwrap_or(u32::MAX) == positioned.id {
                unpositioned.right = Some(other.id);
                other.left = Some(unpositioned.id);
            } else {
                other.right = Some(unpositioned.id);
                unpositioned.left = Some(other.id);
            }
        }
    }
    */

}

#[derive(PartialEq)]
enum NeighborTest {
    Colinear,
    Orthogonal,
    None
}

fn test_neighbor(positioned: &Node, center:& Node, other: &Node) -> NeighborTest {
    let n_matching_neighbors = positioned
        .matching_neighbors(&other)
        .iter().count();

    //debug!("Testing \n{center:?}\n{positioned:?}\n{other:?}\n found {n_matching_neighbors} matches");
    match n_matching_neighbors {
        1 => {NeighborTest::Colinear}
        2 => {NeighborTest::Orthogonal},
        _ => {NeighborTest::None},
    }
}


fn solve() -> String {
    let path = "Day 6/P2/input.txt";
    let data = fs::read_to_string(path).expect("Expected file");

    // Previously we were able to use the distance to avoid actually unfolding the grid
    // This time I think the best way would be to solve where each node is in relation
    // to one another in a globally consistent way. That is, for each node identify their
    // neighbors in up, down, left, right. The constraint to respect is that going:
    // N -> E -> S = E
    // N -> W -> S = W
    // ... And so on
    // We can do this by picking any starting node, and then for each neighbor:
    // Check how many neighbors they share:
    // 1 neighbor = they are opposite sides with respect to the starting node
    // 2 neighbors = they are adjacent with respect to the starting node
    // So we assign the two pairs of opposing sides as N, S and E, W.
    // Now we can iterate over the border, the current selected node is the center node (C)
    // and we proceed by doing the same adjacency test.
    // For each unpositioned neighbor (U), test with a positioned neighbor (P):
    // If 1 shared neighbor: assign the opposite direction of the P with respect to C
    // Ex: P --- C --- U
    // If 2 shared neighbors: one of the neighbors must be C, the other (O) has the same direction to P as U has to C.
    // Ex: P --- C
    //     |     |
    //     O --- U
    // After we have the consistent graph, we can simply pick any node, assign it as (0, 0) and assign the coordinate of its neighbors (S is y+, E is x+)

    let mut nodes: HashMap<u32, Node> = HashMap::new();
    let numbers_regex = Regex::new(r"\d+").unwrap();

    // First we build the graph
    for line in data.lines() {
        let mut line_ids = numbers_regex
            .find_iter(line)
            .map(|x| x.as_str().parse::<u32>().expect("Expected number"));
        //debug!("{line}");
        let main_id = line_ids.next().expect("Got an empty line");
        for node_id in line_ids {
            nodes.entry(node_id)
                .and_modify(
                    |node|
                    {node.neighbors.insert(main_id);}
                )
                .or_insert_with(
                    || {
                        let mut neighbors: HashSet<u32> = HashSet::new();
                        neighbors.insert(main_id);
                        Node::new_with_neighbors(node_id, neighbors)
                    }
                );
            nodes.entry(main_id)
                .and_modify(
                    |node|
                    {node.neighbors.insert(node_id);}
                )
                .or_insert_with(
                    || {
                        let mut neighbors: HashSet<u32> = HashSet::new();
                        neighbors.insert(node_id);
                        Node::new_with_neighbors(main_id, neighbors)
                    }
                );

        }
    }

    // Lets find a corner
    let corner_id = *nodes
        .iter()
        .find(|(_, x)| x.is_corner())
        .expect("Found no corners")
        .0;
    //let corner_id = 4;

    // Now we can just assign a direction to each of its neighbors
    let mut corner = nodes.remove(&corner_id).expect("Did not find corner_id");
    let corner_id = corner.id;
    let mut corner_neighbors = corner.neighbors.iter().cloned();
    debug!("Found corner {corner_id}");
    let corner_down_id = corner_neighbors.next().expect("Expected at least two neighbors in corner");
    let corner_right_id = corner_neighbors.next().expect("Expected at least two neighbors in corner");
    corner.positioned_neighbors.insert(Direction::Down, Neighbor::Node(corner_down_id));
    corner.positioned_neighbors.insert(Direction::Right, Neighbor::Node(corner_right_id));
    corner.positioned_neighbors.insert(Direction::Up, Neighbor::Wall);
    corner.positioned_neighbors.insert(Direction::Left, Neighbor::Wall);
    let mut corner_down = nodes.remove(&corner_down_id).unwrap();
    corner_down.positioned_neighbors.insert(Direction::Up, Neighbor::Node(corner.id));
    let mut corner_right = nodes.remove(&corner_right_id).unwrap();
    corner_right.positioned_neighbors.insert(Direction::Left, Neighbor::Node(corner.id));

    nodes.insert(corner_id, corner);
    nodes.insert(corner_down_id, corner_down);
    nodes.insert(corner_right_id, corner_right);


    debug!("Corner down {corner_down_id}");
    debug!("Corner right {corner_right_id}");

    // Now we can do a first pass to fill out all co-linears (which are all the up and left borders)
    let mut seen: HashSet<u32> = HashSet::new();
    let mut queue: VecDeque<u32> = VecDeque::new();
    queue.push_back(corner_down_id);
    queue.push_back(corner_right_id);

    while let Some(center_id) = queue.pop_front() {
        let mut center = nodes.remove(&center_id).unwrap();

        debug!("Starting on node {center:?}");
        // For each unpositioned node
        for unpositioned_id in center.unknown_neighbors() {
            let mut unpositioned = nodes.remove(&unpositioned_id).unwrap();
            // We look for a colinear positioned node
            for positioned_id in center.known_neighbors() {
                let positioned = nodes.remove(&positioned_id).unwrap();
                if test_neighbor(&positioned, &center, &unpositioned) == NeighborTest::Colinear {
                    debug!("Found a colinear with \n{positioned:?}, \n{center:?}, \n{unpositioned:?}");
                    // If the positioned is in direction +d, then the unpositioned must be in -d
                    for d in Direction::all() {
                        if positioned.positioned_neighbors[&d] == Neighbor::Node(center_id) {
                            debug!("Center is {d:?} of positioned");
                            center.positioned_neighbors.insert(d, Neighbor::Node(unpositioned_id));
                            unpositioned.positioned_neighbors.insert(d.opposite(),  Neighbor::Node(center.id));
                        }
                    }
                }
                nodes.insert(positioned_id, positioned);
            }
            if !seen.contains(&unpositioned_id) {
                queue.push_back(unpositioned_id);
                seen.insert(unpositioned_id);
            }
            nodes.insert(unpositioned_id, unpositioned);
        }
        debug!("After matching colinears {center:?}");
        // We need to assign the walls
        for positioned_id in center.known_neighbors() {
            let positioned = nodes.get(&positioned_id).unwrap();
            if let Some(dir) = center.find_positioned_neighbor(positioned.id) {
                if dir.is_vertical() {
                    if positioned.positioned_neighbors[&Direction::Right] == Neighbor::Wall {
                        center.positioned_neighbors.insert(Direction::Right, Neighbor::Wall);
                    }
                    if positioned.positioned_neighbors[&Direction::Left] == Neighbor::Wall {
                        center.positioned_neighbors.insert(Direction::Left, Neighbor::Wall);
                    }
                }
                if dir.is_horizontal() {
                    if positioned.positioned_neighbors[&Direction::Up] == Neighbor::Wall {
                        center.positioned_neighbors.insert(Direction::Up, Neighbor::Wall);
                    }
                    if positioned.positioned_neighbors[&Direction::Down] == Neighbor::Wall {
                        center.positioned_neighbors.insert(Direction::Down, Neighbor::Wall);
                    }
                }
            }
        }
        debug!("After walls {center:?}");

        // If it is a corner there is one extra wall to put
        if center.is_corner() {
            if [center.positioned_neighbors[&Direction::Left], center.positioned_neighbors[&Direction::Right]].contains(&Neighbor::Wall) {
                if center.positioned_neighbors[&Direction::Up] == Neighbor::Undefined {
                    center.positioned_neighbors.insert(Direction::Up, Neighbor::Wall);
                }
                if center.positioned_neighbors[&Direction::Down] == Neighbor::Undefined {
                    center.positioned_neighbors.insert(Direction::Down, Neighbor::Wall);
                }
            } else if [center.positioned_neighbors[&Direction::Up], center.positioned_neighbors[&Direction::Down]].contains(&Neighbor::Wall) {
                if center.positioned_neighbors[&Direction::Left] == Neighbor::Undefined {
                    center.positioned_neighbors.insert(Direction::Left, Neighbor::Wall);
                }
                if center.positioned_neighbors[&Direction::Right] == Neighbor::Undefined {
                    center.positioned_neighbors.insert(Direction::Right, Neighbor::Wall);
                }
            }
        }

        debug!("After corner walls {center:?}");

        // Now there should be at most one unpositioned node and it should fit right in the last available slot
        if let Some(&last_unpositioned_id) = center.unknown_neighbors().first() {
            let mut last_unpositioned = nodes.remove(&last_unpositioned_id).unwrap();
            if center.positioned_neighbors[&Direction::Right] == Neighbor::Undefined {
                center.positioned_neighbors.insert(Direction::Right, Neighbor::Node(last_unpositioned_id));
                last_unpositioned.positioned_neighbors.insert(Direction::Left, Neighbor::Node(center.id));
            }
            if center.positioned_neighbors[&Direction::Up] == Neighbor::Undefined {
                center.positioned_neighbors.insert(Direction::Up, Neighbor::Node(last_unpositioned_id));
                last_unpositioned.positioned_neighbors.insert(Direction::Down, Neighbor::Node(center.id));
            }
            if center.positioned_neighbors[&Direction::Left] == Neighbor::Undefined {
                center.positioned_neighbors.insert(Direction::Left, Neighbor::Node(last_unpositioned_id));
                last_unpositioned.positioned_neighbors.insert(Direction::Right, Neighbor::Node(center.id));
            }
            if center.positioned_neighbors[&Direction::Down] == Neighbor::Undefined {
                center.positioned_neighbors.insert(Direction::Down, Neighbor::Node(last_unpositioned_id));
                last_unpositioned.positioned_neighbors.insert(Direction::Up, Neighbor::Node(center.id));
            }
            nodes.insert(last_unpositioned_id, last_unpositioned);
        }

        debug!("Center should be full! {center:?}");
        nodes.insert(center_id, center);
    }

    let all_knows_all = nodes.iter().all(
        |(_, x)| x.knows_all()
    );

    debug!("All knows all {all_knows_all}");

    // Now we need to find the position of all nodes
    let mut pos: HashMap<u32, (u32, u32)> = HashMap::new();
    let mut current_node = nodes.get(&corner_id).unwrap();
    pos.insert(current_node.id, (0, 0));
    let mut line_start_node = current_node;
    let mut x = 0;
    let mut y = 0;
    loop {
        if let Neighbor::Node(id) = current_node.positioned_neighbors[&Direction::Right] {
            debug!("Right {id}");
            x += 1;
            pos.insert(id, (x, y));
            current_node = nodes.get(&id).unwrap();
        } else if let Neighbor::Node(id) = line_start_node.positioned_neighbors[&Direction::Down] {
            debug!("Down {id}");
            x = 0;
            y += 1;
            pos.insert(id, (x, y));
            current_node = nodes.get(&id).unwrap();
            line_start_node = current_node;
        } else {
            break;
        }
    }
    debug!("{pos:?}");

    // Now it's just a matter of transforming
    let pos1 = pos.get(&1).unwrap();
    let pos2 = pos.get(&2).unwrap();
    let pos3 = pos.get(&3).unwrap();

    debug!("{pos1:?}, {pos2:?}, {pos3:?}");

    let t_pos1 = (47, 30);
    let t_pos2 = (29, 59);
    let t_pos3 = (56, 35);

    let idx = 2026;
    let posx = pos.get(&idx).unwrap();
    debug!("{posx:?}");

    // Helpers para converter e subtrair com segurança em f32
    let sub_u32 = |p_a: &(u32, u32), p_b: &(u32, u32)| -> (f32, f32) {
        (p_a.0 as f32 - p_b.0 as f32, p_a.1 as f32 - p_b.1 as f32)
    };

    let sub_i32 = |p_a: (i32, i32), p_b: (i32, i32)| -> (f32, f32) {
        (p_a.0 as f32 - p_b.0 as f32, p_a.1 as f32 - p_b.1 as f32)
    };

    // 1. Diferenças em f32
    let dpos2: (f32, f32) = sub_u32(pos2, pos1);
    let dpos3: (f32, f32) = sub_u32(pos3, pos1);
    let t_dpos2: (f32, f32) = sub_i32(t_pos2, t_pos1);
    let t_dpos3: (f32, f32) = sub_i32(t_pos3, t_pos1);

    // 2. Determinante e inverso
    let det: f32 = dpos2.0 * dpos3.1 - dpos3.0 * dpos2.1;
    let inv_det: f32 = 1.0 / det;

    // 3. Elementos da matriz linear A = [[a, b], [c, d]]
    let a: f32 = (t_dpos2.0 * dpos3.1 - t_dpos3.0 * dpos2.1) * inv_det;
    let b: f32 = (t_dpos3.0 * dpos2.0 - t_dpos2.0 * dpos3.0) * inv_det;
    let c: f32 = (t_dpos2.1 * dpos3.1 - t_dpos3.1 * dpos2.1) * inv_det;
    let d: f32 = (t_dpos3.1 * dpos2.0 - t_dpos2.1 * dpos3.0) * inv_det;

    // 4. Aplicar a transformação em `posx`
    let dposx: (f32, f32) = sub_u32(posx, pos1);

    let t_posx_f32: (f32, f32) = (
        t_pos1.0 as f32 + a * dposx.0 + b * dposx.1,
        t_pos1.1 as f32 + c * dposx.0 + d * dposx.1,
    );

    // 5. Converter de volta para (u32, u32)
    let t_posx: (u32, u32) = (
        t_posx_f32.0.round().max(0.0) as u32,
        t_posx_f32.1.round().max(0.0) as u32,
    );

    format!("{t_posx:?}").to_string()
}

fn main() {
    env_logger::init();

    let answer = solve();
    println!("{answer}");
}
