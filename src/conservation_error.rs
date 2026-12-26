use crate::ConservationResult;
use serde::{Deserialize, Serialize};

/// Errors from conservation law operations.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ConservationError {
    InsufficientFunds {
        needed: f64,
        available: f64,
    },
    AgentNotFound(String),
    NegativeAmount,
    /// An amount, budget or cost was NaN or infinite, or a total would be.
    NotFinite,
    AccountExists(String),
    LawViolation(ConservationResult),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insufficient_funds() {
        let err = ConservationError::InsufficientFunds {
            needed: 100.0,
            available: 50.0,
        };
        assert!(matches!(
            err,
            ConservationError::InsufficientFunds {
                needed: 100.0,
                available: 50.0
            }
        ));
    }

    #[test]
    fn test_agent_not_found() {
        let err = ConservationError::AgentNotFound("ghost".to_string());
        assert!(matches!(err, ConservationError::AgentNotFound(s) if s == "ghost"));
    }

    #[test]
    fn test_negative_amount() {
        let err = ConservationError::NegativeAmount;
        assert!(matches!(err, ConservationError::NegativeAmount));
    }

    #[test]
    fn test_law_violation() {
        let result = ConservationResult {
            holds: false,
            expected: 100.0,
            measured: 200.0,
            delta: 100.0,
            tolerance: 0.001,
        };
        let err = ConservationError::LawViolation(result);
        assert!(matches!(err, ConservationError::LawViolation(_)));
    }

    #[test]
    fn test_error_equality() {
        let a = ConservationError::NegativeAmount;
        let b = ConservationError::NegativeAmount;
        assert_eq!(a, b);
    }

    #[test]
    fn test_error_inequality() {
        let a = ConservationError::NegativeAmount;
        let b = ConservationError::AgentNotFound("x".to_string());
        assert_ne!(a, b);
    }

    #[test]
    fn test_error_serde_roundtrip() {
        let err = ConservationError::AgentNotFound("test-agent".to_string());
        let json = serde_json::to_string(&err).unwrap();
        let deserialized: ConservationError = serde_json::from_str(&json).unwrap();
        assert_eq!(err, deserialized);
    }

    #[test]
    fn test_error_serde_insufficient_funds() {
        let err = ConservationError::InsufficientFunds {
            needed: 50.0,
            available: 25.0,
        };
        let json = serde_json::to_string(&err).unwrap();
        let deserialized: ConservationError = serde_json::from_str(&json).unwrap();
        assert_eq!(err, deserialized);
    }

    #[test]
    fn test_error_serde_law_violation() {
        let result = ConservationResult {
            holds: false,
            expected: 100.0,
            measured: 150.0,
            delta: 50.0,
            tolerance: 0.01,
        };
        let err = ConservationError::LawViolation(result);
        let json = serde_json::to_string(&err).unwrap();
        let deserialized: ConservationError = serde_json::from_str(&json).unwrap();
        assert_eq!(err, deserialized);
    }

    #[test]
    fn test_error_debug() {
        let err = ConservationError::AgentNotFound("a".to_string());
        let debug = format!("{:?}", err);
        assert!(debug.contains("AgentNotFound"));
    }

    #[test]
    fn test_error_clone() {
        let err = ConservationError::NegativeAmount;
        let cloned = err.clone();
        assert_eq!(err, cloned);
    }
}
