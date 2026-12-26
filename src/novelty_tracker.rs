use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Tracks V (variety) using Shannon entropy of category distribution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoveltyTracker {
    pub categories: HashMap<String, u64>,
}

impl NoveltyTracker {
    pub fn new() -> Self {
        Self {
            categories: HashMap::new(),
        }
    }

    pub fn record(&mut self, category: &str) {
        let n = self.categories.entry(category.to_string()).or_insert(0);
        *n = n.saturating_add(1);
    }

    /// Shannon entropy of the category distribution.
    /// Returns 0.0 if no categories or single category.
    pub fn variety(&self) -> f64 {
        if self.categories.is_empty() {
            return 0.0;
        }

        let total: u64 = self
            .categories
            .values()
            .fold(0, |a, &b| a.saturating_add(b));
        if total == 0 {
            return 0.0;
        }

        let total_f = total as f64;
        let mut entropy = 0.0;

        for &count in self.categories.values() {
            if count == 0 {
                continue;
            }
            let p = count as f64 / total_f;
            if p > 0.0 {
                entropy -= p * p.ln();
            }
        }

        entropy
    }

    pub fn reset(&mut self) {
        self.categories.clear();
    }
}

impl Default for NoveltyTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_tracker() {
        let tracker = NoveltyTracker::new();
        assert!(tracker.categories.is_empty());
        assert_eq!(tracker.variety(), 0.0);
    }

    #[test]
    fn test_default_tracker() {
        let tracker = NoveltyTracker::default();
        assert!(tracker.categories.is_empty());
    }

    #[test]
    fn test_record_single() {
        let mut tracker = NoveltyTracker::new();
        tracker.record("thinking");
        assert_eq!(tracker.categories.get("thinking"), Some(&1));
    }

    #[test]
    fn test_record_multiple_same() {
        let mut tracker = NoveltyTracker::new();
        tracker.record("thinking");
        tracker.record("thinking");
        tracker.record("thinking");
        assert_eq!(tracker.categories.get("thinking"), Some(&3));
    }

    #[test]
    fn test_record_multiple_categories() {
        let mut tracker = NoveltyTracker::new();
        tracker.record("thinking");
        tracker.record("moving");
        tracker.record("speaking");
        assert_eq!(tracker.categories.len(), 3);
    }

    #[test]
    fn test_variety_single_category() {
        let mut tracker = NoveltyTracker::new();
        tracker.record("thinking");
        assert_eq!(tracker.variety(), 0.0);
    }

    #[test]
    fn test_variety_two_equal() {
        let mut tracker = NoveltyTracker::new();
        tracker.record("a");
        tracker.record("b");
        // H = -(0.5*ln(0.5) + 0.5*ln(0.5)) = ln(2) ≈ 0.693
        let v = tracker.variety();
        assert!((v - 2.0_f64.ln()).abs() < 1e-10);
    }

    #[test]
    fn test_variety_three_equal() {
        let mut tracker = NoveltyTracker::new();
        tracker.record("a");
        tracker.record("b");
        tracker.record("c");
        // H = -(3 * (1/3)*ln(1/3)) = ln(3) ≈ 1.099
        let v = tracker.variety();
        assert!((v - 3.0_f64.ln()).abs() < 1e-10);
    }

    #[test]
    fn test_variety_unequal_distribution() {
        let mut tracker = NoveltyTracker::new();
        tracker.record("a");
        tracker.record("a");
        tracker.record("b");
        // p(a) = 2/3, p(b) = 1/3
        // H = -(2/3*ln(2/3) + 1/3*ln(1/3))
        let v = tracker.variety();
        let expected = -(2.0 / 3.0 * (2.0_f64 / 3.0).ln() + 1.0 / 3.0 * (1.0_f64 / 3.0).ln());
        assert!((v - expected).abs() < 1e-10);
    }

    #[test]
    fn test_variety_empty() {
        let tracker = NoveltyTracker::new();
        assert_eq!(tracker.variety(), 0.0);
    }

    #[test]
    fn test_reset() {
        let mut tracker = NoveltyTracker::new();
        tracker.record("a");
        tracker.record("b");
        tracker.reset();
        assert!(tracker.categories.is_empty());
        assert_eq!(tracker.variety(), 0.0);
    }

    #[test]
    fn test_variety_large_distribution() {
        let mut tracker = NoveltyTracker::new();
        for i in 0..100 {
            tracker.record(&format!("cat_{}", i));
        }
        // H = ln(100)
        let v = tracker.variety();
        assert!((v - 100.0_f64.ln()).abs() < 1e-10);
    }

    #[test]
    fn test_tracker_serde_roundtrip() {
        let mut tracker = NoveltyTracker::new();
        tracker.record("a");
        tracker.record("b");
        tracker.record("a");
        let json = serde_json::to_string(&tracker).unwrap();
        let deserialized: NoveltyTracker = serde_json::from_str(&json).unwrap();
        assert_eq!(tracker.categories, deserialized.categories);
    }

    #[test]
    fn test_tracker_clone() {
        let mut tracker = NoveltyTracker::new();
        tracker.record("a");
        let cloned = tracker.clone();
        assert_eq!(tracker.categories, cloned.categories);
    }
}
