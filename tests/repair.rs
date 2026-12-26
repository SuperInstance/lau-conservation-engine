use lau_conservation_engine::*;

fn ledger() -> ConservationLedger {
    let mut l = ConservationLedger::new(ConservationLaw::default());
    let _ = l.create_account("a", 10.0);
    let _ = l.create_account("b", 10.0);
    l
}

#[test]
fn non_finite_and_negative_amounts_change_nothing() {
    let mut l = ledger();
    for x in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(l.spend("a", x, "c").is_err(), "spend {x}");
        assert!(l.earn("a", x).is_err(), "earn {x}");
        assert!(l.transfer("a", "b", x).is_err(), "transfer {x}");
        assert!(l.update_habit("a", "h", x).is_err(), "habit {x}");
    }
    assert!(l.spend("a", 1e12, "c").is_err());
    assert_eq!(l.total_in_circulation(), 20.0);
}

#[test]
fn creating_an_account_twice_keeps_the_first() {
    let mut l = ledger();
    l.spend("a", 4.0, "c").unwrap();
    let _ = l.create_account("a", 1000.0);
    assert_eq!(l.accounts["a"].balance(), 6.0);
    let _ = l.create_account("n", f64::NAN);
    assert!(!l.accounts.contains_key("n"));
}

#[test]
fn variety_is_over_spending_categories_and_survives_saving() {
    let mut l = ledger();
    for c in ["x", "y", "z"] {
        l.spend("a", 1.0, c).unwrap();
    }
    let v = 3f64.ln();
    let want = 112.0 - v.ln();
    assert!((l.verify_global().expected - want).abs() < 1e-9);
    let back: ConservationLedger =
        serde_json::from_str(&serde_json::to_string(&l).unwrap()).unwrap();
    assert!((back.verify_global().expected - want).abs() < 1e-9);
    assert!((back.accounts["a"].calculate_novelty() - v).abs() < 1e-9);
}

#[test]
fn an_impossible_variety_never_holds() {
    let law = ConservationLaw::default();
    for v in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(!law.verify(v, 112.0).holds, "{v}");
    }
    assert!(law.verify(1.0, 112.0).holds);
}
