pub mod gat;
pub mod hawkes;

use anyhow::{Context, Result};
use gat::GraphAttentionLayer;
use hawkes::HawkesForgettingCurve;
use ncm_core_types::ConceptTensorBatch;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub struct NextConceptNeuralEngine {
    pub num_buckets: usize,
    pub embed_dim: usize,
    pub embeddings: Vec<f32>,
    pub output_weights: Vec<f32>,
    pub output_bias: f32,
    pub gat: GraphAttentionLayer,
    pub hawkes: HawkesForgettingCurve,
    pub learning_rate: f32,
}

impl NextConceptNeuralEngine {
    pub fn new(num_buckets: usize, embed_dim: usize, learning_rate: f32) -> Self {
        let total_embed_params = num_buckets * embed_dim;
        let mut embeddings = Vec::with_capacity(total_embed_params);
        for i in 0..total_embed_params {
            let init_val = ((i as f32 * 0.13).cos()) * 0.08;
            embeddings.push(init_val);
        }

        let total_out_params = embed_dim + 2;
        let mut output_weights = Vec::with_capacity(total_out_params);
        for i in 0..total_out_params {
            let init_val = ((i as f32 * 0.29).sin()) * 0.1;
            output_weights.push(init_val);
        }

        Self {
            num_buckets,
            embed_dim,
            embeddings,
            output_weights,
            output_bias: 0.0,
            gat: GraphAttentionLayer::new(embed_dim),
            hawkes: HawkesForgettingCurve::new(),
            learning_rate,
        }
    }

    pub fn predict_mastery(
        &self,
        concept_id: u32,
        elapsed_seconds: f32,
        difficulty: f32,
        neighbor_weights: &[f32],
    ) -> (f32, f32) {
        let bucket = (concept_id as usize) % self.num_buckets;
        let offset = bucket * self.embed_dim;
        let raw_embed = &self.embeddings[offset..offset + self.embed_dim];

        let context_embed = self.gat.aggregate_context(raw_embed, neighbor_weights);
        let retention = self.hawkes.compute_retention(elapsed_seconds, difficulty);

        let mut logit = self.output_bias;
        for d in 0..self.embed_dim {
            logit += context_embed[d] * self.output_weights[d];
        }
        logit += retention * self.output_weights[self.embed_dim];
        logit += difficulty * self.output_weights[self.embed_dim + 1];

        let mastery_prob = 1.0 / (1.0 + (-logit.clamp(-15.0, 15.0)).exp());
        (mastery_prob, retention)
    }

    pub fn train_on_batch(
        &mut self,
        batch: &ConceptTensorBatch,
        neighbor_weights: &[f32],
    ) -> (f32, f32) {
        if batch.row_count == 0 {
            return (0.0, 0.0);
        }

        let mut total_loss = 0.0f32;
        let mut correct_preds = 0usize;
        let lr = self.learning_rate;

        for row in 0..batch.row_count {
            let base = row * batch.feature_dim;
            let concept_id = batch.data[base] as u32;
            let target_correct = batch.data[base + 1];
            let elapsed_seconds = batch.data[base + 2];
            let difficulty = batch.data[base + 3];

            let (pred_prob, retention) =
                self.predict_mastery(concept_id, elapsed_seconds, difficulty, neighbor_weights);

            let eps = 1e-6;
            let p = pred_prob.clamp(eps, 1.0 - eps);
            let loss = -(target_correct * p.ln() + (1.0 - target_correct) * (1.0 - p).ln());
            total_loss += loss;

            let pred_label = if pred_prob >= 0.5 { 1.0 } else { 0.0 };
            if (pred_label - target_correct).abs() < 0.1 {
                correct_preds += 1;
            }

            let grad_logit = pred_prob - target_correct;
            let bucket = (concept_id as usize) % self.num_buckets;
            let offset = bucket * self.embed_dim;

            for d in 0..self.embed_dim {
                let emb_val = self.embeddings[offset + d];
                let w_val = self.output_weights[d];

                self.output_weights[d] -= lr * grad_logit * emb_val;
                self.embeddings[offset + d] -= lr * grad_logit * w_val;
            }

            self.output_weights[self.embed_dim] -= lr * grad_logit * retention;
            self.output_weights[self.embed_dim + 1] -= lr * grad_logit * difficulty;
            self.output_bias -= lr * grad_logit;

            self.hawkes
                .update_parameters(grad_logit, elapsed_seconds, difficulty, lr);
        }

        let avg_loss = total_loss / batch.row_count as f32;
        let accuracy = (correct_preds as f32 / batch.row_count as f32) * 100.0;
        (avg_loss, accuracy)
    }

    pub fn save_checkpoint<P: AsRef<Path>>(&self, path: P) -> Result<usize> {
        let file = File::create(path).context("Gagal membuat file checkpoint")?;
        let mut writer = BufWriter::new(file);

        let mut bytes_written = 0usize;
        for &val in &self.embeddings {
            let b = val.to_le_bytes();
            writer.write_all(&b)?;
            bytes_written += b.len();
        }
        for &val in &self.output_weights {
            let b = val.to_le_bytes();
            writer.write_all(&b)?;
            bytes_written += b.len();
        }
        let bias_b = self.output_bias.to_le_bytes();
        writer.write_all(&bias_b)?;
        bytes_written += bias_b.len();

        writer.flush()?;
        Ok(bytes_written)
    }
}
