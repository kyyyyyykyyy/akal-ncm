pub struct GraphAttentionLayer {
    pub embed_dim: usize,
    pub attn_weights: Vec<f32>,
}

impl GraphAttentionLayer {
    pub fn new(embed_dim: usize) -> Self {
        let mut attn_weights = Vec::with_capacity(embed_dim);
        for i in 0..embed_dim {
            let val = ((i as f32 * 0.37).sin() * 0.15) + 0.05;
            attn_weights.push(val);
        }
        Self {
            embed_dim,
            attn_weights,
        }
    }

    pub fn aggregate_context(&self, self_embed: &[f32], neighbor_weights: &[f32]) -> Vec<f32> {
        let mut out = vec![0.0f32; self.embed_dim];
        let neighbor_signal: f32 = if neighbor_weights.is_empty() {
            0.5
        } else {
            let sum: f32 = neighbor_weights.iter().sum();
            (sum / neighbor_weights.len() as f32).clamp(0.05, 1.0)
        };

        for d in 0..self.embed_dim {
            let gate = (self.attn_weights[d] * neighbor_signal).tanh();
            out[d] = self_embed[d] + (gate * 0.25);
        }
        out
    }
}
