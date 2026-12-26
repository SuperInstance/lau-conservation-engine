# Changelog

## 0.2.0

- Negative, NaN and infinite amounts, budgets and habit costs are refused. `earn`, `create_account` and `EnergyAccount::update_habit` now return a `Result`.
- `create_account` no longer replaces an existing account.
- `verify_global` measures variety over spending categories, as documented (it used habit names).
- The spending categories are saved with the ledger (they were lost on load).
- `verify` never holds for a negative, NaN or infinite variety.
- README corrected: `tick` raises every habit cost, used or not.
