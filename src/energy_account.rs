use crate::ConservationError;
use crate::NoveltyTracker;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Per-agent energy tracking.
/// Amounts must be finite and zero or more.
pub(crate) fn check(x: f64) -> Result<(), ConservationError> {
    if !x.is_finite() {
        Err(ConservationError::NotFinite)
    } else if x < 0.0 {
        Err(ConservationError::NegativeAmount)
    } else {
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnergyAccount {
    pub agent_id: String,
    pub budget: f64,
    pub spent: f64,
    pub earned: f64,
    pub habits: HashMap<String, f64>,
    pub novelty_factor: f64,
    #[serde(default)]
    category_tracker: NoveltyTracker,
}

impl EnergyAccount {
    pub fn new(agent_id: String, budget: f64) -> Self {
        Self {
            agent_id,
            budget,
            spent: 0.0,
            earned: 0.0,
            habits: HashMap::new(),
            novelty_factor: 0.0,
            category_tracker: NoveltyTracker::new(),
        }
    }

    pub fn spend(&mut self, amount: f64, category: &str) -> Result<(), ConservationError> {
        check(amount)?;
        if !self.balance().is_finite() || !(self.spent + amount).is_finite() {
            return Err(ConservationError::NotFinite);
        }
        if amount > self.balance() {
            return Err(ConservationError::InsufficientFunds {
                needed: amount,
                available: self.balance(),
            });
        }
        self.spent += amount;
        self.category_tracker.record(category);
        Ok(())
    }

    pub fn earn(&mut self, amount: f64) -> Result<(), ConservationError> {
        self.can_earn(amount)?;
        self.earned += amount;
        Ok(())
    }

    pub fn balance(&self) -> f64 {
        self.budget + self.earned - self.spent
    }

    pub fn update_habit(&mut self, name: &str, cost: f64) -> Result<(), ConservationError> {
        check(cost)?;
        self.habits.insert(name.to_string(), cost);
        Ok(())
    }

    pub fn decay_habits(&mut self, rate: f64) {
        for cost in self.habits.values_mut() {
            // Unused pathways get pruned: cost increases slightly
            let next = *cost + rate * *cost;
            // A rate that would give a negative or non-finite cost is ignored.
            if next.is_finite() && next >= 0.0 {
                *cost = next;
            }
        }
    }

    fn can_earn(&self, amount: f64) -> Result<(), ConservationError> {
        check(amount)?;
        if !(self.earned + amount).is_finite() || !(self.balance() + amount).is_finite() {
            return Err(ConservationError::NotFinite);
        }
        Ok(())
    }

    pub(crate) fn categories(&self) -> &HashMap<String, u64> {
        &self.category_tracker.categories
    }

    pub(crate) fn check_receive(&self, amount: f64) -> Result<(), ConservationError> {
        self.can_earn(amount)
    }

    pub fn calculate_novelty(&self) -> f64 {
        self.category_tracker.variety()
    }

    pub fn record_category(&mut self, category: &str) {
        self.category_tracker.record(category);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_account() {
        let account = EnergyAccount::new("agent-1".to_string(), 100.0);
        assert_eq!(account.agent_id, "agent-1");
        assert_eq!(account.budget, 100.0);
        assert_eq!(account.spent, 0.0);
        assert_eq!(account.earned, 0.0);
        assert_eq!(account.balance(), 100.0);
    }

    #[test]
    fn test_spend_basic() {
        let mut account = EnergyAccount::new("a".to_string(), 100.0);
        account.spend(30.0, "thinking").unwrap();
        assert_eq!(account.spent, 30.0);
        assert_eq!(account.balance(), 70.0);
    }

    #[test]
    fn test_spend_insufficient() {
        let mut account = EnergyAccount::new("a".to_string(), 10.0);
        let result = account.spend(20.0, "thinking");
        assert!(result.is_err());
        match result.unwrap_err() {
            ConservationError::InsufficientFunds { needed, available } => {
                assert_eq!(needed, 20.0);
                assert_eq!(available, 10.0);
            }
            _ => panic!("Wrong error"),
        }
    }

    #[test]
    fn test_spend_negative() {
        let mut account = EnergyAccount::new("a".to_string(), 100.0);
        let result = account.spend(-5.0, "thinking");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ConservationError::NegativeAmount
        ));
    }

    #[test]
    fn test_spend_exact_balance() {
        let mut account = EnergyAccount::new("a".to_string(), 100.0);
        account.spend(100.0, "all_in").unwrap();
        assert_eq!(account.balance(), 0.0);
    }

    #[test]
    fn test_earn_basic() {
        let mut account = EnergyAccount::new("a".to_string(), 100.0);
        account.earn(25.0).unwrap();
        assert_eq!(account.earned, 25.0);
        assert_eq!(account.balance(), 125.0);
    }

    #[test]
    fn test_earn_after_spend() {
        let mut account = EnergyAccount::new("a".to_string(), 100.0);
        account.spend(50.0, "thinking").unwrap();
        account.earn(25.0).unwrap();
        assert_eq!(account.balance(), 75.0);
    }

    #[test]
    fn test_balance_calculation() {
        let mut account = EnergyAccount::new("a".to_string(), 200.0);
        account.earn(50.0).unwrap();
        account.spend(30.0, "thinking").unwrap();
        account.spend(20.0, "moving").unwrap();
        // budget + earned - spent = 200 + 50 - 50 = 200
        assert_eq!(account.balance(), 200.0);
    }

    #[test]
    fn test_update_habit() {
        let mut account = EnergyAccount::new("a".to_string(), 100.0);
        account.update_habit("routine1", 5.0).unwrap();
        assert_eq!(account.habits.get("routine1"), Some(&5.0));
    }

    #[test]
    fn test_update_habit_overwrite() {
        let mut account = EnergyAccount::new("a".to_string(), 100.0);
        account.update_habit("routine1", 5.0).unwrap();
        account.update_habit("routine1", 3.0).unwrap();
        assert_eq!(account.habits.get("routine1"), Some(&3.0));
    }

    #[test]
    fn test_decay_habits() {
        let mut account = EnergyAccount::new("a".to_string(), 100.0);
        account.update_habit("routine1", 10.0).unwrap();
        account.decay_habits(0.1); // 10% increase
        assert!((account.habits.get("routine1").unwrap() - 11.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_decay_habits_multiple() {
        let mut account = EnergyAccount::new("a".to_string(), 100.0);
        account.update_habit("r1", 10.0).unwrap();
        account.update_habit("r2", 20.0).unwrap();
        account.decay_habits(0.05);
        assert!((account.habits.get("r1").unwrap() - 10.5).abs() < f64::EPSILON);
        assert!((account.habits.get("r2").unwrap() - 21.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_decay_habits_zero_rate() {
        let mut account = EnergyAccount::new("a".to_string(), 100.0);
        account.update_habit("r1", 10.0).unwrap();
        account.decay_habits(0.0);
        assert_eq!(account.habits.get("r1"), Some(&10.0));
    }

    #[test]
    fn test_novelty_single_category() {
        let mut account = EnergyAccount::new("a".to_string(), 100.0);
        account.record_category("thinking");
        account.record_category("thinking");
        account.record_category("thinking");
        // Single category: entropy = 0
        assert_eq!(account.calculate_novelty(), 0.0);
    }

    #[test]
    fn test_novelty_multiple_categories() {
        let mut account = EnergyAccount::new("a".to_string(), 100.0);
        account.record_category("thinking");
        account.record_category("moving");
        // Two equal categories: entropy = ln(2) ≈ 0.693
        let novelty = account.calculate_novelty();
        assert!((novelty - 2.0_f64.ln()).abs() < 1e-10);
    }

    #[test]
    fn test_novelty_no_categories() {
        let account = EnergyAccount::new("a".to_string(), 100.0);
        assert_eq!(account.calculate_novelty(), 0.0);
    }

    #[test]
    fn test_account_serde_roundtrip() {
        let mut account = EnergyAccount::new("a".to_string(), 100.0);
        account.spend(10.0, "thinking").unwrap();
        account.earn(5.0).unwrap();
        account.update_habit("routine", 3.0).unwrap();

        let json = serde_json::to_string(&account).unwrap();
        let deserialized: EnergyAccount = serde_json::from_str(&json).unwrap();
        assert_eq!(account.agent_id, deserialized.agent_id);
        assert_eq!(account.budget, deserialized.budget);
        assert_eq!(account.spent, deserialized.spent);
        assert_eq!(account.earned, deserialized.earned);
        assert_eq!(account.balance(), deserialized.balance());
    }

    #[test]
    fn test_multiple_spends() {
        let mut account = EnergyAccount::new("a".to_string(), 100.0);
        account.spend(10.0, "a").unwrap();
        account.spend(20.0, "b").unwrap();
        account.spend(30.0, "c").unwrap();
        assert_eq!(account.spent, 60.0);
        assert_eq!(account.balance(), 40.0);
    }

    #[test]
    fn test_spend_with_earn_then_spend() {
        let mut account = EnergyAccount::new("a".to_string(), 50.0);
        account.spend(40.0, "first").unwrap();
        assert_eq!(account.balance(), 10.0);
        account.earn(50.0).unwrap();
        assert_eq!(account.balance(), 60.0);
        account.spend(30.0, "second").unwrap();
        assert_eq!(account.balance(), 30.0);
    }
}
