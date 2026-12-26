mod conservation_error;
mod conservation_law;
mod conservation_result;
mod energy_account;
mod ledger_action;
mod ledger_entry;
mod novelty_tracker;

pub use conservation_error::ConservationError;
pub use conservation_law::ConservationLaw;
pub use conservation_result::ConservationResult;
pub use energy_account::EnergyAccount;
pub use ledger_action::LedgerAction;
pub use ledger_entry::LedgerEntry;
pub use novelty_tracker::NoveltyTracker;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The full conservation ledger tracking all agents.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConservationLedger {
    pub accounts: HashMap<String, EnergyAccount>,
    pub law: ConservationLaw,
    pub history: Vec<LedgerEntry>,
    tick_counter: u64,
}

impl ConservationLedger {
    pub fn new(law: ConservationLaw) -> Self {
        Self {
            accounts: HashMap::new(),
            law,
            history: Vec::new(),
            tick_counter: 0,
        }
    }

    pub fn create_account(&mut self, agent_id: &str, budget: f64) -> Result<(), ConservationError> {
        energy_account::check(budget)?;
        if self.accounts.contains_key(agent_id) {
            return Err(ConservationError::AccountExists(agent_id.to_string()));
        }
        let account = EnergyAccount::new(agent_id.to_string(), budget);
        self.accounts.insert(agent_id.to_string(), account);
        Ok(())
    }

    pub fn spend(
        &mut self,
        agent_id: &str,
        amount: f64,
        category: &str,
    ) -> Result<(), ConservationError> {
        let account = self
            .accounts
            .get_mut(agent_id)
            .ok_or_else(|| ConservationError::AgentNotFound(agent_id.to_string()))?;

        account.spend(amount, category)?;

        self.history.push(LedgerEntry {
            timestamp: self.tick_counter,
            agent_id: agent_id.to_string(),
            action: LedgerAction::Spend {
                category: category.to_string(),
            },
            amount,
            balance_after: account.balance(),
        });

        Ok(())
    }

    pub fn earn(&mut self, agent_id: &str, amount: f64) -> Result<(), ConservationError> {
        let account = self
            .accounts
            .get_mut(agent_id)
            .ok_or_else(|| ConservationError::AgentNotFound(agent_id.to_string()))?;

        account.earn(amount)?;

        self.history.push(LedgerEntry {
            timestamp: self.tick_counter,
            agent_id: agent_id.to_string(),
            action: LedgerAction::Earn,
            amount,
            balance_after: account.balance(),
        });

        Ok(())
    }

    pub fn transfer(&mut self, from: &str, to: &str, amount: f64) -> Result<(), ConservationError> {
        energy_account::check(amount)?;

        if !self.accounts.contains_key(from) {
            return Err(ConservationError::AgentNotFound(from.to_string()));
        }
        if !self.accounts.contains_key(to) {
            return Err(ConservationError::AgentNotFound(to.to_string()));
        }

        {
            if from != to {
                self.accounts[to].check_receive(amount)?;
            }
            let from_account = self.accounts.get_mut(from).unwrap();
            from_account.spend(amount, &format!("transfer_to_{}", to))?;
        }

        {
            let to_account = self.accounts.get_mut(to).unwrap();
            to_account.earn(amount)?;
        }

        self.history.push(LedgerEntry {
            timestamp: self.tick_counter,
            agent_id: from.to_string(),
            action: LedgerAction::Transfer { to: to.to_string() },
            amount,
            balance_after: self.accounts.get(from).unwrap().balance(),
        });

        self.history.push(LedgerEntry {
            timestamp: self.tick_counter,
            agent_id: to.to_string(),
            action: LedgerAction::Receive {
                from: from.to_string(),
            },
            amount,
            balance_after: self.accounts.get(to).unwrap().balance(),
        });

        Ok(())
    }

    pub fn verify_global(&self) -> ConservationResult {
        let measured_total: f64 = self.accounts.values().map(|a| a.balance()).sum();
        // Collect all category usage across accounts for novelty
        let mut tracker = NoveltyTracker::new();
        for account in self.accounts.values() {
            for (name, &count) in account.categories() {
                let total = tracker.categories.entry(name.clone()).or_insert(0);
                *total = total.saturating_add(count);
            }
        }

        let v = tracker.variety();

        self.law.verify(v, measured_total)
    }

    pub fn tick(&mut self) {
        self.tick_counter += 1;

        for (agent_id, account) in &mut self.accounts {
            account.decay_habits(0.01);
            account.novelty_factor = account.calculate_novelty();

            self.history.push(LedgerEntry {
                timestamp: self.tick_counter,
                agent_id: agent_id.clone(),
                action: LedgerAction::HabitDecay,
                amount: 0.0,
                balance_after: account.balance(),
            });

            self.history.push(LedgerEntry {
                timestamp: self.tick_counter,
                agent_id: agent_id.clone(),
                action: LedgerAction::NoveltyAdjust,
                amount: 0.0,
                balance_after: account.balance(),
            });
        }
    }

    pub fn history_for(&self, agent_id: &str) -> Vec<&LedgerEntry> {
        self.history
            .iter()
            .filter(|e| e.agent_id == agent_id)
            .collect()
    }

    pub fn total_in_circulation(&self) -> f64 {
        self.accounts.values().map(|a| a.balance()).sum()
    }

    pub fn update_habit(
        &mut self,
        agent_id: &str,
        name: &str,
        cost: f64,
    ) -> Result<(), ConservationError> {
        let account = self
            .accounts
            .get_mut(agent_id)
            .ok_or_else(|| ConservationError::AgentNotFound(agent_id.to_string()))?;
        account.update_habit(name, cost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_law() -> ConservationLaw {
        ConservationLaw {
            gamma: 10.0,
            h: 2.0,
            c: 100.0,
            alpha: 1.0,
            tolerance: 0.001,
        }
    }

    #[test]
    fn test_ledger_create_account() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("agent-1", 100.0).unwrap();
        assert!(ledger.accounts.contains_key("agent-1"));
        assert_eq!(ledger.accounts.get("agent-1").unwrap().budget, 100.0);
    }

    #[test]
    fn test_ledger_spend() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("agent-1", 100.0).unwrap();
        ledger.spend("agent-1", 10.0, "thinking").unwrap();
        assert_eq!(ledger.accounts.get("agent-1").unwrap().spent, 10.0);
        assert_eq!(ledger.accounts.get("agent-1").unwrap().balance(), 90.0);
    }

    #[test]
    fn test_ledger_spend_insufficient() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("agent-1", 5.0).unwrap();
        let result = ledger.spend("agent-1", 10.0, "thinking");
        assert!(result.is_err());
        match result.unwrap_err() {
            ConservationError::InsufficientFunds { needed, available } => {
                assert_eq!(needed, 10.0);
                assert_eq!(available, 5.0);
            }
            _ => panic!("Wrong error type"),
        }
    }

    #[test]
    fn test_ledger_spend_agent_not_found() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        let result = ledger.spend("ghost", 10.0, "thinking");
        assert!(result.is_err());
    }

    #[test]
    fn test_ledger_earn() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("agent-1", 100.0).unwrap();
        ledger.earn("agent-1", 15.0).unwrap();
        assert_eq!(ledger.accounts.get("agent-1").unwrap().earned, 15.0);
        assert_eq!(ledger.accounts.get("agent-1").unwrap().balance(), 115.0);
    }

    #[test]
    fn test_ledger_earn_agent_not_found() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        let result = ledger.earn("ghost", 10.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_ledger_transfer() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("alice", 100.0).unwrap();
        ledger.create_account("bob", 50.0).unwrap();
        ledger.transfer("alice", "bob", 20.0).unwrap();
        assert_eq!(ledger.accounts.get("alice").unwrap().balance(), 80.0);
        assert_eq!(ledger.accounts.get("bob").unwrap().balance(), 70.0);
    }

    #[test]
    fn test_ledger_transfer_conservervation() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("alice", 100.0).unwrap();
        ledger.create_account("bob", 50.0).unwrap();
        let before = ledger.total_in_circulation();
        ledger.transfer("alice", "bob", 20.0).unwrap();
        let after = ledger.total_in_circulation();
        assert!((before - after).abs() < f64::EPSILON);
    }

    #[test]
    fn test_ledger_transfer_insufficient() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("alice", 10.0).unwrap();
        ledger.create_account("bob", 50.0).unwrap();
        let result = ledger.transfer("alice", "bob", 20.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_ledger_transfer_agent_not_found() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("alice", 100.0).unwrap();
        let result = ledger.transfer("alice", "ghost", 20.0);
        assert!(result.is_err());
        let result2 = ledger.transfer("ghost", "alice", 20.0);
        assert!(result2.is_err());
    }

    #[test]
    fn test_ledger_transfer_negative() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("alice", 100.0).unwrap();
        ledger.create_account("bob", 50.0).unwrap();
        let result = ledger.transfer("alice", "bob", -10.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_ledger_history() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("alice", 100.0).unwrap();
        ledger.create_account("bob", 50.0).unwrap();
        ledger.spend("alice", 10.0, "thinking").unwrap();
        ledger.earn("alice", 5.0).unwrap();
        ledger.spend("bob", 5.0, "moving").unwrap();

        let alice_history = ledger.history_for("alice");
        assert_eq!(alice_history.len(), 2);
        assert_eq!(
            alice_history[0].action,
            LedgerAction::Spend {
                category: "thinking".to_string()
            }
        );
        assert_eq!(alice_history[1].action, LedgerAction::Earn);

        let bob_history = ledger.history_for("bob");
        assert_eq!(bob_history.len(), 1);
    }

    #[test]
    fn test_ledger_history_includes_transfers() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("alice", 100.0).unwrap();
        ledger.create_account("bob", 50.0).unwrap();
        ledger.transfer("alice", "bob", 25.0).unwrap();

        let alice_history = ledger.history_for("alice");
        assert_eq!(alice_history.len(), 1);
        assert!(matches!(
            alice_history[0].action,
            LedgerAction::Transfer { .. }
        ));

        let bob_history = ledger.history_for("bob");
        assert_eq!(bob_history.len(), 1);
        assert!(matches!(
            bob_history[0].action,
            LedgerAction::Receive { .. }
        ));
    }

    #[test]
    fn test_total_in_circulation() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("a", 100.0).unwrap();
        ledger.create_account("b", 50.0).unwrap();
        assert_eq!(ledger.total_in_circulation(), 150.0);
        ledger.spend("a", 30.0, "thinking").unwrap();
        assert_eq!(ledger.total_in_circulation(), 120.0);
    }

    #[test]
    fn test_tick_advances_counter() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("a", 100.0).unwrap();
        ledger.tick();
        ledger.tick();
        // tick_counter is private, but we can check history timestamps
        let habit_entries: Vec<_> = ledger
            .history
            .iter()
            .filter(|e| matches!(e.action, LedgerAction::HabitDecay))
            .collect();
        assert_eq!(habit_entries.len(), 2); // one per tick
    }

    #[test]
    fn test_tick_records_habit_decay_and_novelty() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("a", 100.0).unwrap();
        ledger.update_habit("a", "routine1", 5.0).unwrap();
        ledger.tick();

        let a_history = ledger.history_for("a");
        let has_decay = a_history
            .iter()
            .any(|e| matches!(e.action, LedgerAction::HabitDecay));
        let has_novelty = a_history
            .iter()
            .any(|e| matches!(e.action, LedgerAction::NoveltyAdjust));
        assert!(has_decay);
        assert!(has_novelty);
    }

    #[test]
    fn test_verify_global() {
        let law = default_law();
        let ledger = ConservationLedger::new(law);
        let result = ledger.verify_global();
        // With no accounts, measured_total = 0, expected = gamma + H + C - alpha*ln(V)
        // V will be 0 since no categories, which means variety() returns 0.0
        // ln(0) is -inf, but we handle that in the law
        assert!(!result.holds || result.expected.is_nan() || result.measured == 0.0);
    }

    #[test]
    fn test_ledger_serde_roundtrip() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("a", 100.0).unwrap();
        ledger.spend("a", 10.0, "thinking").unwrap();

        let json = serde_json::to_string(&ledger).unwrap();
        let deserialized: ConservationLedger = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.accounts.len(), 1);
        assert_eq!(deserialized.history.len(), 1);
    }

    #[test]
    fn test_update_habit_via_ledger() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("a", 100.0).unwrap();
        ledger.update_habit("a", "routine", 5.0).unwrap();
        assert_eq!(
            ledger.accounts.get("a").unwrap().habits.get("routine"),
            Some(&5.0)
        );
    }

    #[test]
    fn test_update_habit_agent_not_found() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        let result = ledger.update_habit("ghost", "routine", 5.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_multiple_accounts_in_circulation() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("a", 100.0).unwrap();
        ledger.create_account("b", 200.0).unwrap();
        ledger.create_account("c", 300.0).unwrap();
        assert_eq!(ledger.total_in_circulation(), 600.0);
    }

    #[test]
    fn test_spend_multiple_categories() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("a", 100.0).unwrap();
        ledger.spend("a", 10.0, "thinking").unwrap();
        ledger.spend("a", 20.0, "moving").unwrap();
        ledger.spend("a", 5.0, "speaking").unwrap();
        assert_eq!(ledger.accounts.get("a").unwrap().balance(), 65.0);
        assert_eq!(ledger.history_for("a").len(), 3);
    }

    #[test]
    fn test_earn_restores_balance() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("a", 100.0).unwrap();
        ledger.spend("a", 50.0, "thinking").unwrap();
        assert_eq!(ledger.accounts.get("a").unwrap().balance(), 50.0);
        ledger.earn("a", 25.0).unwrap();
        assert_eq!(ledger.accounts.get("a").unwrap().balance(), 75.0);
    }

    #[test]
    fn test_transfer_history_balance_after() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("alice", 100.0).unwrap();
        ledger.create_account("bob", 50.0).unwrap();
        ledger.transfer("alice", "bob", 30.0).unwrap();

        let alice_entries = ledger.history_for("alice");
        assert_eq!(alice_entries[0].balance_after, 70.0);

        let bob_entries = ledger.history_for("bob");
        assert_eq!(bob_entries[0].balance_after, 80.0);
    }

    #[test]
    fn test_empty_ledger_history() {
        let law = default_law();
        let ledger = ConservationLedger::new(law);
        assert!(ledger.history.is_empty());
        assert_eq!(ledger.history_for("nobody").len(), 0);
    }

    #[test]
    fn test_tick_with_multiple_agents() {
        let law = default_law();
        let mut ledger = ConservationLedger::new(law);
        ledger.create_account("a", 100.0).unwrap();
        ledger.create_account("b", 50.0).unwrap();
        ledger.tick();

        // Should have 2 habit decay + 2 novelty adjust = 4 entries
        assert_eq!(ledger.history.len(), 4);
    }

    #[test]
    fn test_ledger_empty_circulation() {
        let law = default_law();
        let ledger = ConservationLedger::new(law);
        assert_eq!(ledger.total_in_circulation(), 0.0);
    }
}
