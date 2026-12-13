use petgraph::graph::{DiGraph, NodeIndex};
use std::collections::HashMap;

pub struct ConceptGraphEngine {
    graph: DiGraph<u32, f32>,
    node_map: HashMap<u32, NodeIndex>,
}

impl ConceptGraphEngine {
    pub fn new() -> Self {
        Self {
            graph: DiGraph::new(),
            node_map: HashMap::new(),
        }
    }

    pub fn get_or_insert_concept(&mut self, concept_id: u32) -> NodeIndex {
        if let Some(&idx) = self.node_map.get(&concept_id) {
            idx
        } else {
            let idx = self.graph.add_node(concept_id);
            self.node_map.insert(concept_id, idx);
            idx
        }
    }

    pub fn observe_transition(&mut self, from_concept: u32, to_concept: u32, success_signal: f32) {
        if from_concept == to_concept {
            return;
        }
        let u = self.get_or_insert_concept(from_concept);
        let v = self.get_or_insert_concept(to_concept);

        if let Some(edge_idx) = self.graph.find_edge(u, v) {
            if let Some(weight) = self.graph.edge_weight_mut(edge_idx) {
                *weight = (*weight * 0.95) + (success_signal * 0.05);
            }
        } else {
            self.graph.add_edge(u, v, success_signal.max(0.1));
        }
    }

    pub fn get_neighbor_candidates(&self, concept_id: u32) -> Vec<(u32, f32)> {
        let mut results = Vec::new();
        if let Some(&u) = self.node_map.get(&concept_id) {
            for edge in self.graph.neighbors(u) {
                if let Some(edge_idx) = self.graph.find_edge(u, edge) {
                    let target_concept = self.graph[edge];
                    let weight = self.graph[edge_idx];
                    results.push((target_concept, weight));
                }
            }
        }
        results
    }

    pub fn stats(&self) -> (usize, usize) {
        (self.graph.node_count(), self.graph.edge_count())
    }
}

impl Default for ConceptGraphEngine {
    fn default() -> Self {
        Self::new()
    }
}
