use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use crate::audio::decoder::DecodedClip;

/// Default clip cache budget: 128 MB so idle RAM with 100 clips stays under 200 MB.
pub const DEFAULT_CACHE_MAX_BYTES: usize = 128 * 1024 * 1024;

pub struct ClipCache {
    max_bytes: usize,
    used_bytes: usize,
    entries: HashMap<String, Arc<DecodedClip>>,
    order: VecDeque<String>,
}

impl ClipCache {
    pub fn new(max_bytes: usize) -> Self {
        Self {
            max_bytes: max_bytes.max(1024),
            used_bytes: 0,
            entries: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    pub fn get(&mut self, sound_id: &str) -> Option<Arc<DecodedClip>> {
        let clip = self.entries.get(sound_id).cloned()?;
        self.touch(sound_id);
        Some(clip)
    }

    pub fn insert(&mut self, sound_id: String, clip: Arc<DecodedClip>) {
        let clip_bytes = clip.memory_bytes();
        if clip_bytes > self.max_bytes {
            return;
        }

        if let Some(prev) = self.entries.remove(&sound_id) {
            self.used_bytes = self.used_bytes.saturating_sub(prev.memory_bytes());
            self.order.retain(|id| id != &sound_id);
        }

        while self.used_bytes + clip_bytes > self.max_bytes {
            let Some(oldest_id) = self.order.pop_front() else {
                break;
            };
            if let Some(evicted) = self.entries.remove(&oldest_id) {
                self.used_bytes = self.used_bytes.saturating_sub(evicted.memory_bytes());
            }
        }

        self.used_bytes += clip_bytes;
        self.entries.insert(sound_id.clone(), clip);
        self.order.push_back(sound_id);
    }

    pub fn remove(&mut self, sound_id: &str) {
        if let Some(removed) = self.entries.remove(sound_id) {
            self.used_bytes = self.used_bytes.saturating_sub(removed.memory_bytes());
            self.order.retain(|id| id != sound_id);
        }
    }

    pub fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    fn touch(&mut self, sound_id: &str) {
        self.order.retain(|id| id != sound_id);
        self.order.push_back(sound_id.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_clip(sample_count: usize) -> Arc<DecodedClip> {
        Arc::new(DecodedClip {
            samples: vec![0.0; sample_count],
            sample_rate: 48_000,
            duration_ms: 100,
            normalize_gain: 1.0,
        })
    }

    #[test]
    fn evicts_least_recently_used_when_budget_exceeded() {
        // Each clip = 200 f32s = 800 bytes; budget = 1700 bytes -> holds 2 clips max
        let mut cache = ClipCache::new(1700);
        cache.insert("a".into(), make_clip(200));
        cache.insert("b".into(), make_clip(200));
        assert!(cache.get("a").is_some()); // 'a' becomes MRU, 'b' becomes LRU
        cache.insert("c".into(), make_clip(200));

        assert!(cache.get("a").is_some());
        assert!(cache.get("c").is_some());
        assert!(cache.get("b").is_none());
        assert_eq!(cache.used_bytes(), 1600);
    }
}
