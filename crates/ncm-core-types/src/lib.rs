use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConceptEvent {
    pub user_id: u64,
    pub concept_id: u32,
    pub is_correct: f32,
    pub elapsed_seconds: f32,
    pub difficulty_level: f32,
}

#[derive(Debug, Clone)]
pub struct ConceptTensorBatch {
    pub batch_index: usize,
    pub row_count: usize,
    pub feature_dim: usize,
    pub data: Vec<f32>,
}

impl ConceptTensorBatch {
    pub fn from_events(batch_index: usize, events: &[ConceptEvent]) -> Self {
        let feature_dim = 4;
        let mut data = Vec::with_capacity(events.len() * feature_dim);

        for ev in events {
            data.push(ev.concept_id as f32);
            data.push(ev.is_correct);
            data.push(ev.elapsed_seconds);
            data.push(ev.difficulty_level);
        }

        Self {
            batch_index,
            row_count: events.len(),
            feature_dim,
            data,
        }
    }

    pub fn memory_bytes(&self) -> usize {
        self.data.len() * std::mem::size_of::<f32>()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NextConceptRecommendation {
    pub user_id: u64,
    pub current_concept_id: u32,
    pub recommended_concept_id: u32,
    pub predicted_mastery: f32,
    pub retention_score: f32,
    pub reason: String,
}
