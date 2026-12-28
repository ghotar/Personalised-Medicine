//! Shared pool for constructs.
//! Primitives may write here as a side effect.
//! Every entry keeps full provenance for explainability.

use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub struct PoolEntry {
    pub sequence: String,
    pub modality: String,
    pub source_expr: String,   // full Lisp form — explainability
    pub reward: f32,
    pub tumor_allele_sim: f32,
    pub wildtype_allele_sim: f32,
    pub notes: String,
}

#[derive(Clone)]
pub struct SharedPool {
    inner: Arc<Mutex<Vec<PoolEntry>>>,
}

impl SharedPool {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Side-effect write. Zero-reward entries are still stored so the agent can learn.
    pub fn insert(&self, entry: PoolEntry) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.push(entry);
        }
    }

    pub fn len(&self) -> usize {
        self.inner.lock().map(|g| g.len()).unwrap_or(0)
    }

    pub fn top_k(&self, k: usize) -> Vec<PoolEntry> {
        let mut entries = self.inner.lock().map(|g| g.clone()).unwrap_or_default();
        entries.sort_by(|a, b| b.reward.partial_cmp(&a.reward).unwrap_or(std::cmp::Ordering::Equal));
        entries.into_iter().take(k).collect()
    }

    /// Explain a single entry (full provenance).
    pub fn explain(&self, idx: usize) -> Option<String> {
        self.inner.lock().ok().and_then(|g| {
            g.get(idx).map(|e| {
                format!(
                    "seq={} modality={} reward={:.3} tumor_sim={:.3} wt_sim={:.3}\nsource: {}\nnotes: {}",
                    e.sequence, e.modality, e.reward, e.tumor_allele_sim, e.wildtype_allele_sim, e.source_expr, e.notes
                )
            })
        })
    }
}

impl Default for SharedPool {
    fn default() -> Self {
        Self::new()
    }
}
