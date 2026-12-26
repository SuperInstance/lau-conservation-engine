use crate::ConservationResult;
use serde::{Deserialize, Serialize};

/// The immutable conservation law: γ + H = C − α·ln(V)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConservationLaw {
    /// Energy input rate (solar panel)
    pub gamma: f64,
    /// Habit (routine) energy consumption per tick
    pub h: f64,
    /// Total energy capacity
    pub c: f64,
    /// Novelty cost coefficient
    pub alpha: f64,
    /// Verification tolerance
    pub tolerance: f64,
}

impl Default for ConservationLaw {
    fn default() -> Self {
        Self {
            gamma: 10.0,
            h: 2.0,
            c: 100.0,
            alpha: 1.0,
            tolerance: 0.001,
        }
    }
}

impl ConservationLaw {
    /// Calculate expected total: gamma + H + C - alpha * ln(V)
    /// When V is 0 or 1, ln(V) term is 0 (no novelty cost for no variety)
    pub fn expected_total(&self, v: f64) -> f64 {
        // No variety carries no cost. A negative, NaN or infinite V is
        // impossible, and gives NaN so that the check cannot pass.
        let ln_v = if v == 0.0 {
            0.0
        } else if v > 0.0 && v.is_finite() {
            v.ln()
        } else {
            f64::NAN
        };
        self.gamma + self.h + self.c - self.alpha * ln_v
    }

    /// Verify if measured_total ≈ gamma + H + C - alpha*ln(V) within tolerance
    pub fn verify(&self, v: f64, measured_total: f64) -> ConservationResult {
        let expected = self.expected_total(v);
        let delta = (measured_total - expected).abs();
        let holds = delta.is_finite() && self.tolerance.is_finite() && delta <= self.tolerance;
        ConservationResult {
            holds,
            expected,
            measured: measured_total,
            delta,
            tolerance: self.tolerance,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_law() {
        let law = ConservationLaw::default();
        assert_eq!(law.gamma, 10.0);
        assert_eq!(law.h, 2.0);
        assert_eq!(law.c, 100.0);
        assert_eq!(law.alpha, 1.0);
        assert_eq!(law.tolerance, 0.001);
    }

    #[test]
    fn test_expected_total_basic() {
        let law = ConservationLaw {
            gamma: 10.0,
            h: 5.0,
            c: 100.0,
            alpha: 1.0,
            tolerance: 0.001,
        };
        // With V = 1, ln(1) = 0
        let expected = law.expected_total(1.0);
        assert!((expected - 115.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_expected_total_with_novelty() {
        let law = ConservationLaw {
            gamma: 10.0,
            h: 5.0,
            c: 100.0,
            alpha: 2.0,
            tolerance: 0.001,
        };
        // V = e (Euler's number), ln(e) = 1
        let expected = law.expected_total(std::f64::consts::E);
        assert!((expected - 113.0).abs() < 1e-10);
    }

    #[test]
    fn test_verify_holds() {
        let law = ConservationLaw {
            gamma: 10.0,
            h: 5.0,
            c: 100.0,
            alpha: 1.0,
            tolerance: 0.001,
        };
        let result = law.verify(1.0, 115.0);
        assert!(result.holds);
        assert!((result.delta).abs() < 0.001);
    }

    #[test]
    fn test_verify_does_not_hold() {
        let law = ConservationLaw {
            gamma: 10.0,
            h: 5.0,
            c: 100.0,
            alpha: 1.0,
            tolerance: 0.001,
        };
        let result = law.verify(1.0, 200.0);
        assert!(!result.holds);
    }

    #[test]
    fn test_verify_within_tolerance() {
        let law = ConservationLaw {
            gamma: 10.0,
            h: 5.0,
            c: 100.0,
            alpha: 1.0,
            tolerance: 0.1,
        };
        let result = law.verify(1.0, 115.05);
        assert!(result.holds);
    }

    #[test]
    fn test_verify_zero_v() {
        let law = ConservationLaw {
            gamma: 10.0,
            h: 5.0,
            c: 100.0,
            alpha: 1.0,
            tolerance: 0.001,
        };
        // V = 0 should treat ln(0) as 0
        let result = law.verify(0.0, 115.0);
        assert!(result.holds);
    }

    #[test]
    fn test_verify_negative_v() {
        let law = ConservationLaw {
            gamma: 10.0,
            h: 5.0,
            c: 100.0,
            alpha: 1.0,
            tolerance: 0.001,
        };
        let result = law.verify(-1.0, 115.0);
        assert!(!result.holds); // ln of a negative variety is not defined
    }

    #[test]
    fn test_verify_large_alpha() {
        let law = ConservationLaw {
            gamma: 10.0,
            h: 5.0,
            c: 100.0,
            alpha: 100.0,
            tolerance: 0.001,
        };
        // V = e, so alpha * ln(V) = 100 * 1 = 100
        // expected = 115 - 100 = 15
        let result = law.verify(std::f64::consts::E, 15.0);
        assert!(result.holds);
    }

    #[test]
    fn test_law_serde_roundtrip() {
        let law = ConservationLaw::default();
        let json = serde_json::to_string(&law).unwrap();
        let deserialized: ConservationLaw = serde_json::from_str(&json).unwrap();
        assert_eq!(law.gamma, deserialized.gamma);
        assert_eq!(law.h, deserialized.h);
        assert_eq!(law.c, deserialized.c);
        assert_eq!(law.alpha, deserialized.alpha);
        assert_eq!(law.tolerance, deserialized.tolerance);
    }

    #[test]
    fn test_law_clone() {
        let law = ConservationLaw::default();
        let cloned = law.clone();
        assert_eq!(law.gamma, cloned.gamma);
    }

    #[test]
    fn test_expected_total_v_between_0_and_1() {
        let law = ConservationLaw {
            gamma: 10.0,
            h: 5.0,
            c: 100.0,
            alpha: 1.0,
            tolerance: 0.001,
        };
        // V = 0.5, ln(0.5) < 0, so -alpha * ln(0.5) > 0
        let expected = law.expected_total(0.5);
        assert!(expected > 115.0);
    }
}
