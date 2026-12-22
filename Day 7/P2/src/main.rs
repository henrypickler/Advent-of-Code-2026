use std::{collections::{HashMap, HashSet, VecDeque}, fs};
use log::debug;
use regex::Regex;

#[derive(Hash, Debug, PartialEq, Eq, Clone)]
struct NodeId(String);

#[derive(Debug, Clone, Copy)]
struct Position(i32, i32);

impl Position {
    fn new(x: i32, y: i32) -> Self { Position {0: x, 1: y} }
}

#[derive(Debug)]
enum Instruction {
    Absolute(Position),
    Relative(NodeId, Position),
    Between(NodeId, NodeId)
}

#[derive(Debug)]
enum Node {
    Known(Position),
    // I'll assume only one instruction per node
    Unknown(Instruction)
}

enum SolveResult {
    Solved(Node),
    Needs(Vec<NodeId>)
}

impl Node {
    fn solve(&self, nodes: &HashMap<NodeId, Node>) -> SolveResult {
        debug!("Trying to solve {self:?}");
        match self {
            Node::Known(position) => {
                debug!("Already solved!");
                return SolveResult::Solved(Node::Known(*position))
            },
            Node::Unknown(instruction) => {
                match instruction {
                    Instruction::Absolute(pos) => {
                        debug!("Know absolute position!");
                        return SolveResult::Solved(Node::Known(*pos))
                    },
                    Instruction::Relative(reference, pos) => {
                        if let Node::Known(ref_pos) = nodes.get(&reference).unwrap() {
                            let x = ref_pos.0 + pos.0;
                            let y= ref_pos.1 + pos.1;
                            let new_pos = Position::new(x, y);
                            debug!("Calculated position from {reference:?} ({ref_pos:?}) and got {new_pos:?}");
                            return SolveResult::Solved(Node::Known(new_pos));
                        }
                        debug!("Still need {reference:?}");
                        return SolveResult::Needs(vec![reference.clone()]);
                    },
                    Instruction::Between(idx_a, idx_b) => {
                        if let Node::Known(pos_a) = nodes.get(idx_a).unwrap() 
                            && let Node::Known(pos_b) = nodes.get(idx_b).unwrap() {
                                let x = (pos_a.0 + pos_b.0)/2;
                                let y = (pos_a.1 + pos_b.1)/2;
                                let new_pos = Position::new(x, y);
                                debug!("Calculated position from {idx_a:?} ({pos_a:?}) and {idx_b:?} ({pos_b:?}) got {new_pos:?}");
                                return SolveResult::Solved(Node::Known(new_pos))
                        } else {
                            let mut needs = vec![];
                            if let Node::Unknown(_) = nodes.get(idx_a).unwrap() {
                                needs.push(idx_a.clone());
                            }
                            if let Node::Unknown(_) = nodes.get(idx_b).unwrap() {
                                needs.push(idx_b.clone());
                            }
                            debug!("Some nodes are unknown still: {needs:?}");
                            return SolveResult::Needs(needs);
                        }
                        
                    },
                }
            }
        }
    }
}

fn str_to_id(id_str: &str) -> NodeId {
    return NodeId {0: id_str.to_string()};
}

fn parse_file_into_unknown_nodes(data: &str) -> HashMap<NodeId, Node> {
    // Lets first parse all lines as unknown nodes with their instructions
    let mut nodes: HashMap<NodeId, Node> = HashMap::new();
    for line in data.lines() {
        debug!("Starting with line {line}");
        let instruction: Instruction;

        let pos_regex = Regex::new(r"(-?[\d]+),\+*(-?[\d]+)").unwrap();

        // Absolute: X is at 123,456
        if line.contains("at") {
            let (_, [x_str, y_str]) = pos_regex
                .captures(line)
                .unwrap()
                .extract();

            let y = y_str.trim().parse::<i32>().expect("Needed a number");
            let x = x_str.trim().parse::<i32>().expect("Needed a number");
            debug!("Absolute: {x}, {y}");
            instruction = Instruction::Absolute(Position::new(x, y));
        // Relative: Y is -2,+8 from X
        } else if line.contains("from") {
            let (_, [x_str, y_str]) = pos_regex
                .captures(line)
                .unwrap()
                .extract();
            
            let y = y_str.trim().parse::<i32>().expect("Needed a number");
            let x = x_str.trim().parse::<i32>().expect("Needed a number");

            let source_id_str_regex = Regex::new("from ([A-Z]+)").unwrap();
            let (_, [source_id_str]) = source_id_str_regex
                .captures(line)
                .unwrap()
                .extract();
            let source_id = str_to_id(source_id_str);
            debug!("Relative: {x}, {y} to {source_id:?}");
            instruction = Instruction::Relative(source_id, Position::new(x, y));
        // Between: Z is between X and Y
        } else if line.contains("between") {
            let source_ids_str_regex = Regex::new("between ([A-Z]+) and ([A-Z]+)").unwrap();
            let (_, [first_source_id_str, second_source_id_str]) = source_ids_str_regex
                .captures(line)
                .unwrap()
                .extract();
            
            let first_id = str_to_id(first_source_id_str);
            let second_id = str_to_id(second_source_id_str);
            debug!("Between: {first_id:?}, {second_id:?}");
            instruction = Instruction::Between(first_id, second_id);
        } else {
            unreachable!();
        }

        let id_regex = Regex::new("([A-Z]+) is").unwrap();
        let (_, [id_str]) = id_regex
            .captures(line)
            .unwrap()
            .extract();

        nodes.insert(str_to_id(id_str), Node::Unknown(instruction));
    }
    nodes
}


fn solve() -> String {
    let path = "Day 7/P2/input.txt";
    let data = fs::read_to_string(path).expect("Expected file");

    let mut nodes = parse_file_into_unknown_nodes(&data);

    debug!("Printing nodes!");
    for (k, v) in &nodes {
        debug!("{k:?}: {v:?}");
    }

    // Now that we have a list of unknown nodes, we can just keep iterating until we solve all
    // I'll intentionally avoid recursion
    let mut queue: VecDeque<NodeId> = VecDeque::new();
    let node_count = 0;
    let mut defined_nodes = HashSet::new();
    let mut seen_nodes = HashSet::new();
    for (k, node) in &nodes {
        defined_nodes.insert(k.clone());
        seen_nodes.insert(k.clone());
        if let Node::Unknown(instruction) = node {
            match instruction {
                Instruction::Absolute(position) => {},
                Instruction::Relative(node_id, position) => {seen_nodes.insert(node_id.clone());},
                Instruction::Between(node_id, node_id1) => {
                    seen_nodes.insert(node_id.clone());
                    seen_nodes.insert(node_id1.clone());
                },
            }
        }
    }

    debug!("{seen_nodes:?}");
    debug!("{defined_nodes:?}");
    let diff = seen_nodes.difference(&defined_nodes);
    debug!("{diff:?}");
    return "".to_string();

    //NNHDMS 
    let idx = str_to_id("PHJDF");
    queue.push_back(idx.clone());

    while let Some(id) = queue.pop_front() {
        debug!("Investigating {id:?}");
        let node = nodes.remove(&id).unwrap();
        match node.solve(&nodes) {
            SolveResult::Solved(node) => {
                debug!("Readding {id:?}");
                nodes.insert(id, node);
            },
            SolveResult::Needs(needed_ids) => {
                for needed_id in needed_ids {
                    queue.push_front(needed_id);
                }
                queue.push_back(id.clone());
                debug!("Readding after solving {id:?}");
                nodes.insert(id, node);
            }
        }
        debug!("\n");
    }

    debug!("After solving: ");
    for (k, v) in &nodes {
        debug!("{k:?}: {v:?}");
    }

    if let Node::Known(shovel_pos) = nodes.get(&idx).unwrap() {
        return format!("{},{}", shovel_pos.0, shovel_pos.1);
    }
    "DID NOT FIND".to_string()
}

fn main() {
    env_logger::init();

    let answer = solve();
    println!("{answer}");
}
