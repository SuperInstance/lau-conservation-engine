use serde::{Deserialize, Serialize};

/// Actions recorded in the ledger.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum LedgerAction {
    Spend { category: String },
    Earn,
    Transfer { to: String },
    Receive { from: String },
    HabitDecay,
    NoveltyAdjust,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spend_action_equality() {
        let a = LedgerAction::Spend {
            category: "thinking".to_string(),
        };
        let b = LedgerAction::Spend {
            category: "thinking".to_string(),
        };
        assert_eq!(a, b);
    }

    #[test]
    fn test_spend_action_inequality() {
        let a = LedgerAction::Spend {
            category: "thinking".to_string(),
        };
        let b = LedgerAction::Spend {
            category: "moving".to_string(),
        };
        assert_ne!(a, b);
    }

    #[test]
    fn test_transfer_action() {
        let action = LedgerAction::Transfer {
            to: "bob".to_string(),
        };
        assert!(matches!(action, LedgerAction::Transfer { to } if to == "bob"));
    }

    #[test]
    fn test_receive_action() {
        let action = LedgerAction::Receive {
            from: "alice".to_string(),
        };
        assert!(matches!(action, LedgerAction::Receive { from } if from == "alice"));
    }

    #[test]
    fn test_earn_action() {
        let action = LedgerAction::Earn;
        assert!(matches!(action, LedgerAction::Earn));
    }

    #[test]
    fn test_habit_decay_action() {
        let action = LedgerAction::HabitDecay;
        assert!(matches!(action, LedgerAction::HabitDecay));
    }

    #[test]
    fn test_novelty_adjust_action() {
        let action = LedgerAction::NoveltyAdjust;
        assert!(matches!(action, LedgerAction::NoveltyAdjust));
    }

    #[test]
    fn test_action_serde_roundtrip() {
        let actions = vec![
            LedgerAction::Spend {
                category: "thinking".to_string(),
            },
            LedgerAction::Earn,
            LedgerAction::Transfer {
                to: "bob".to_string(),
            },
            LedgerAction::Receive {
                from: "alice".to_string(),
            },
            LedgerAction::HabitDecay,
            LedgerAction::NoveltyAdjust,
        ];
        let json = serde_json::to_string(&actions).unwrap();
        let deserialized: Vec<LedgerAction> = serde_json::from_str(&json).unwrap();
        assert_eq!(actions, deserialized);
    }

    #[test]
    fn test_action_clone() {
        let action = LedgerAction::Spend {
            category: "test".to_string(),
        };
        let cloned = action.clone();
        assert_eq!(action, cloned);
    }

    #[test]
    fn test_action_debug() {
        let action = LedgerAction::Earn;
        let debug_str = format!("{:?}", action);
        assert!(debug_str.contains("Earn"));
    }
}
