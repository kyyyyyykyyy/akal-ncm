pub struct HawkesForgettingCurve {
    pub base_decay: f32,
    pub difficulty_sensitivity: f32,
}

impl HawkesForgettingCurve {
    pub fn new() -> Self {
        Self {
            base_decay: 0.015,
            difficulty_sensitivity: 0.04,
        }
    }

    pub fn compute_retention(&self, elapsed_seconds: f32, difficulty: f32) -> f32 {
        let normalized_hours = (elapsed_seconds / 3600.0).clamp(0.0, 720.0);
        let lambda = self.base_decay + (self.difficulty_sensitivity * difficulty.clamp(0.0, 1.0));
        (-lambda * normalized_hours).exp().clamp(0.01, 1.0)
    }

    pub fn update_parameters(&mut self, error_grad: f32, elapsed_seconds: f32, difficulty: f32, lr: f32) {
        let normalized_hours = (elapsed_seconds / 3600.0).clamp(0.0, 720.0);
        self.base_decay = (self.base_decay - lr * error_grad * normalized_hours * 0.01).clamp(0.001, 0.5);
        self.difficulty_sensitivity = (self.difficulty_sensitivity - lr * error_grad * normalized_hours * difficulty * 0.01).clamp(0.001, 0.5);
    }
}

impl Default for HawkesForgettingCurve {
    fn default() -> Self {
        Self::new()
    }
}
