use crate::LedgerAction;
use serde::{Deserialize, Serialize};

/// A single entry in the conservation ledger.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub timestamp: u64,
    pub agent_id: String,
    pub action: LedgerAction,
    pub amount: f64,
    pub balance_after: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ledger_entry_creation() {
        let entry = LedgerEntry {
            timestamp: 1,
            agent_id: "agent-1".to_string(),
            action: LedgerAction::Earn,
            amount: 50.0,
            balance_after: 150.0,
        };
        assert_eq!(entry.timestamp, 1);
        assert_eq!(entry.agent_id, "agent-1");
        assert_eq!(entry.amount, 50.0);
        assert_eq!(entry.balance_after, 150.0);
    }

    #[test]
    fn test_ledger_entry_with_spend() {
        let entry = LedgerEntry {
            timestamp: 2,
            agent_id: "a".to_string(),
            action: LedgerAction::Spend {
                category: "thinking".to_string(),
            },
            amount: 10.0,
            balance_after: 90.0,
        };
        assert!(matches!(entry.action, LedgerAction::Spend { category } if category == "thinking"));
    }

    #[test]
    fn test_ledger_entry_with_transfer() {
        let entry = LedgerEntry {
            timestamp: 3,
            agent_id: "alice".to_string(),
            action: LedgerAction::Transfer {
                to: "bob".to_string(),
            },
            amount: 25.0,
            balance_after: 75.0,
        };
        assert!(matches!(entry.action, LedgerAction::Transfer { to } if to == "bob"));
    }

    #[test]
    fn test_ledger_entry_with_receive() {
        let entry = LedgerEntry {
            timestamp: 3,
            agent_id: "bob".to_string(),
            action: LedgerAction::Receive {
                from: "alice".to_string(),
            },
            amount: 25.0,
            balance_after: 125.0,
        };
        assert!(matches!(entry.action, LedgerAction::Receive { from } if from == "alice"));
    }

    #[test]
    fn test_ledger_entry_serde_roundtrip() {
        let entry = LedgerEntry {
            timestamp: 42,
            agent_id: "agent-x".to_string(),
            action: LedgerAction::Spend {
                category: "computing".to_string(),
            },
            amount: 33.3,
            balance_after: 66.7,
        };
        let json = serde_json::to_string(&entry).unwrap();
        let deserialized: LedgerEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(entry.timestamp, deserialized.timestamp);
        assert_eq!(entry.agent_id, deserialized.agent_id);
        assert_eq!(entry.amount, deserialized.amount);
        assert_eq!(entry.balance_after, deserialized.balance_after);
    }

    #[test]
    fn test_ledger_entry_clone() {
        let entry = LedgerEntry {
            timestamp: 1,
            agent_id: "a".to_string(),
            action: LedgerAction::Earn,
            amount: 10.0,
            balance_after: 110.0,
        };
        let cloned = entry.clone();
        assert_eq!(entry.timestamp, cloned.timestamp);
        assert_eq!(entry.agent_id, cloned.agent_id);
    }

    #[test]
    fn test_ledger_entry_zero_amount() {
        let entry = LedgerEntry {
            timestamp: 5,
            agent_id: "a".to_string(),
            action: LedgerAction::HabitDecay,
            amount: 0.0,
            balance_after: 100.0,
        };
        assert_eq!(entry.amount, 0.0);
    }
}
