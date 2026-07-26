use blazetools::stats::cocomo::{compute_cocomo, print_cocomo};

#[test]
fn test_compute_cocomo_basic() {
    let estimates = compute_cocomo(50000.0, 120000);
    assert_eq!(estimates.len(), 3);
    assert!(estimates[0].person_months < estimates[1].person_months);
    assert!(estimates[2].person_months > estimates[1].person_months);
    for est in &estimates {
        assert!(est.person_months > 0.0);
        assert!(est.duration_months > 0.0);
        assert!(est.team_size > 0.0);
        assert!(est.cost_dollars > 0.0);
    }
}

#[test]
fn test_compute_cocomo_small_project() {
    let estimates = compute_cocomo(1000.0, 120000);
    for est in &estimates {
        assert!(est.person_months > 0.0);
        assert!(est.duration_months > 0.0);
    }
}

#[test]
fn test_compute_cocomo_zero_code() {
    let estimates = compute_cocomo(0.0, 120000);
    for est in &estimates {
        assert_eq!(est.person_months, 0.0);
        assert_eq!(est.cost_dollars, 0.0);
    }
}

#[test]
fn test_print_cocomo_output() {
    let estimates = compute_cocomo(50000.0, 120000);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = print_cocomo(&estimates);
    }));
    assert!(result.is_ok());
}
