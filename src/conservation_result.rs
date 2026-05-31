use serde::{Deserialize, Serialize};

/// Result of verifying the conservation law.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConservationResult {
    pub holds: bool,
    pub expected: f64,
    pub measured: f64,
    pub delta: f64,
    pub tolerance: f64,
}

impl ConservationResult {
    pub fn explanation(&self) -> String {
        if self.holds {
            format!(
                "Conservation law holds: measured {:.6} ≈ expected {:.6} (δ={:.6} ≤ tol={:.6})",
                self.measured, self.expected, self.delta, self.tolerance
            )
        } else {
            format!(
                "Conservation law VIOLATED: measured {:.6} ≠ expected {:.6} (δ={:.6} > tol={:.6})",
                self.measured, self.expected, self.delta, self.tolerance
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_holds_explanation() {
        let result = ConservationResult {
            holds: true,
            expected: 100.0,
            measured: 100.0005,
            delta: 0.0005,
            tolerance: 0.001,
        };
        let expl = result.explanation();
        assert!(expl.contains("holds"));
        assert!(expl.contains("100.000"));
    }

    #[test]
    fn test_violated_explanation() {
        let result = ConservationResult {
            holds: false,
            expected: 100.0,
            measured: 105.0,
            delta: 5.0,
            tolerance: 0.001,
        };
        let expl = result.explanation();
        assert!(expl.contains("VIOLATED"));
        assert!(expl.contains("105.000"));
    }

    #[test]
    fn test_result_clone() {
        let result = ConservationResult {
            holds: true,
            expected: 100.0,
            measured: 100.0,
            delta: 0.0,
            tolerance: 0.001,
        };
        let cloned = result.clone();
        assert_eq!(result.holds, cloned.holds);
    }

    #[test]
    fn test_result_serde_roundtrip() {
        let result = ConservationResult {
            holds: true,
            expected: 100.0,
            measured: 100.0005,
            delta: 0.0005,
            tolerance: 0.001,
        };
        let json = serde_json::to_string(&result).unwrap();
        let deserialized: ConservationResult = serde_json::from_str(&json).unwrap();
        assert_eq!(result.holds, deserialized.holds);
        assert!((result.expected - deserialized.expected).abs() < f64::EPSILON);
    }

    #[test]
    fn test_result_zero_delta() {
        let result = ConservationResult {
            holds: true,
            expected: 50.0,
            measured: 50.0,
            delta: 0.0,
            tolerance: 0.001,
        };
        assert!(result.holds);
        assert_eq!(result.delta, 0.0);
    }
}
