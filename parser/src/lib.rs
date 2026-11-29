use std::collections::HashMap;

pub struct BuildingGraph {
    pub nodes: Vec<Node>,
    pub rooms: HashMap<String, Vec<u32>>,
}

pub struct Node {
    pub id: u32,
    pub x: u32,
    pub y: u32,
    pub floor: i8,
    pub edges: Vec<Edge>,
}

pub struct Edge {
    pub to: u32,
    pub weight: u32,
    pub kind: EdgeKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeKind {
    BF,
    NBF,
}
