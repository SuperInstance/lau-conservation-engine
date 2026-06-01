# lau-conservation-engine

> Runtime conservation law verifier — continuously tracks energy flow and verifies γ + H = C − α·ln(V)

## What This Does

Runtime conservation law verifier — continuously tracks energy flow and verifies γ + H = C − α·ln(V). Part of the PLATO/LAU ecosystem — a mathematically rigorous framework for building educational agents that learn, teach, and evolve.

## The Key Idea

This crate implements the core abstractions needed for its domain, with a focus on correctness, composability, and conservation guarantees. Every public type is serializable (serde), every algorithm is tested, and every invariant is verified.

## Install

```bash
cargo add lau-conservation-engine
```

## Quick Start

See the API Reference below for complete usage. Key entry points:

```rust
use lau_conservation_engine::*;
// See types and methods below for complete usage
```

## API Reference

```rust
pub struct EnergyAccount 
    pub fn new(agent_id: String, budget: f64) -> Self 
    pub fn spend(&mut self, amount: f64, category: &str) -> Result<(), ConservationError> 
    pub fn earn(&mut self, amount: f64) 
    pub fn balance(&self) -> f64 
    pub fn update_habit(&mut self, name: &str, cost: f64) 
    pub fn decay_habits(&mut self, rate: f64) 
    pub fn calculate_novelty(&self) -> f64 
    pub fn record_category(&mut self, category: &str) 
pub struct LedgerEntry 
pub enum ConservationError 
pub enum LedgerAction 
pub struct NoveltyTracker 
    pub fn new() -> Self 
    pub fn record(&mut self, category: &str) 
    pub fn variety(&self) -> f64 
    pub fn reset(&mut self) 
pub struct ConservationLaw 
    pub fn expected_total(&self, v: f64) -> f64 
    pub fn verify(&self, v: f64, measured_total: f64) -> ConservationResult 
pub struct ConservationResult 
    pub fn explanation(&self) -> String 
pub struct ConservationLedger 
    pub fn new(law: ConservationLaw) -> Self 
    pub fn create_account(&mut self, agent_id: &str, budget: f64) 
    pub fn spend(
    pub fn earn(&mut self, agent_id: &str, amount: f64) -> Result<(), ConservationError> 
    pub fn transfer(
    pub fn verify_global(&self) -> ConservationResult 
    pub fn tick(&mut self) 
    pub fn history_for(&self, agent_id: &str) -> Vec<&LedgerEntry> 
    pub fn total_in_circulation(&self) -> f64 
    pub fn update_habit(
```

## How It Works

Read the source in `src/` for full implementation details. All algorithms are documented with inline comments explaining the mathematical foundations.

## The Math

This crate implements formal mathematical constructs. See the source documentation for theorem statements and proofs of correctness.

## Testing

**105 tests** covering construction, serialization, correctness properties, edge cases, and composability with other lau-* crates.

## License

MIT
