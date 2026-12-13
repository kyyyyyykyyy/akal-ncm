use ncm_core_types::NextConceptRecommendation;

pub struct AdaptiveBanditPolicy {
    pub target_flow_mastery: f32,
}

impl AdaptiveBanditPolicy {
    pub fn new(target_flow_mastery: f32) -> Self {
        Self {
            target_flow_mastery: target_flow_mastery.clamp(0.5, 0.9),
        }
    }

    pub fn select_next_concept(
        &self,
        user_id: u64,
        current_concept_id: u32,
        candidates: &[(u32, f32, f32)],
    ) -> NextConceptRecommendation {
        if candidates.is_empty() {
            let fallback_id = (current_concept_id + 1) % 100_000;
            return NextConceptRecommendation {
                user_id,
                current_concept_id,
                recommended_concept_id: fallback_id,
                predicted_mastery: 0.72,
                retention_score: 0.95,
                reason: "Eksplorasi konsep lanjutan berurutan (Flow State)".to_string(),
            };
        }

        let mut best_candidate = candidates[0];
        let mut best_score = f32::MAX;

        for &(cand_id, pred_mastery, retention) in candidates {
            let flow_distance = (pred_mastery - self.target_flow_mastery).abs();
            let urgency_bonus = (1.0 - retention) * 0.25;
            let score = flow_distance - urgency_bonus;

            if score < best_score {
                best_score = score;
                best_candidate = (cand_id, pred_mastery, retention);
            }
        }

        let reason = if best_candidate.2 < 0.65 {
            "Penguatan memori sebelum kurva lupa turun (Spaced Reinforcement)".to_string()
        } else {
            "Zona Belajar Optimal: tantangan seimbang dengan pemahaman saat ini".to_string()
        };

        NextConceptRecommendation {
            user_id,
            current_concept_id,
            recommended_concept_id: best_candidate.0,
            predicted_mastery: best_candidate.1,
            retention_score: best_candidate.2,
            reason,
        }
    }
}
