// Independent-model development boundary.
//
// Planned components:
// 1. Tokenizer and versioned vocabulary format.
// 2. Tensor and numerical kernels.
// 3. Transformer model definition.
// 4. Training loop, checkpoint format, and deterministic tests.
// 5. Inference runtime with no mandatory remote service.
//
// No pretrained model is included in this starter. A genuinely independent
// model requires a documented training corpus, compute, evaluation, and
// reproducible training runs.

#[derive(Debug, Clone)]
pub struct ModelConfig {
    pub vocabulary_size: usize,
    pub context_length: usize,
    pub hidden_size: usize,
    pub layer_count: usize,
}

impl ModelConfig {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.vocabulary_size == 0 || self.context_length == 0
            || self.hidden_size == 0 || self.layer_count == 0 {
            return Err("all model dimensions must be greater than zero");
        }
        Ok(())
    }
}
