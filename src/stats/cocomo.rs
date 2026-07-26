//! COCOMO cost estimation (Basic COCOMO, Boehm 1981).
//!
//! Provides [`compute_cocomo`] for calculating effort, duration, team size,
//! and cost across three project modes, and [`print_cocomo`] for table output.

use anyhow::Result;

// ─── COCOMO constants ────────────────────────────────────────────────────

/// Basic COCOMO coefficients for three project modes.
struct CocomoMode {
    name: &'static str,
    description: &'static str,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
}

const COCOMO_MODES: &[CocomoMode] = &[
    CocomoMode {
        name: "Organic",
        description: "Small teams, familiar environment",
        a: 2.4,
        b: 1.05,
        c: 2.5,
        d: 0.38,
    },
    CocomoMode {
        name: "Semi-detached",
        description: "Mixed experience, intermediate complexity",
        a: 3.0,
        b: 1.12,
        c: 2.5,
        d: 0.35,
    },
    CocomoMode {
        name: "Embedded",
        description: "Tight constraints, high complexity",
        a: 3.6,
        b: 1.20,
        c: 2.5,
        d: 0.32,
    },
];

/// COCOMO estimate for a single project mode.
pub struct CocomoEstimate {
    pub name: &'static str,
    pub description: &'static str,
    pub person_months: f64,
    pub duration_months: f64,
    pub team_size: f64,
    pub cost_dollars: f64,
}

/// Compute Basic COCOMO estimates for all three project modes.
pub fn compute_cocomo(total_code: f64, salary_per_year: u64) -> Vec<CocomoEstimate> {
    let kloc = total_code / 1000.0;
    let hourly_rate = salary_per_year as f64 / 2080.0;
    let cost_per_person_month = hourly_rate * 160.0;

    COCOMO_MODES
        .iter()
        .map(|mode| {
            let person_months = mode.a * kloc.powf(mode.b);
            let duration_months = mode.c * person_months.powf(mode.d);
            let team_size = if duration_months > 0.0 {
                person_months / duration_months
            } else {
                0.0
            };
            let cost_dollars = person_months * cost_per_person_month;

            CocomoEstimate {
                name: mode.name,
                description: mode.description,
                person_months,
                duration_months,
                team_size,
                cost_dollars,
            }
        })
        .collect()
}

/// Print COCOMO estimates table.
pub fn print_cocomo(estimates: &[CocomoEstimate]) -> Result<()> {
    println!();
    let sep = "─".repeat(79);
    println!("{sep}");
    println!("   COCOMO Cost Estimates (Basic COCOMO, Boehm 1981)");
    println!("{sep}");
    println!(
        " {:<16} {:>14} {:>14} {:>10} {:>14}",
        "Mode", "Person-Months", "Duration (mo)", "Team", "Cost (USD)"
    );
    println!("{sep}");

    for est in estimates {
        println!(
            " {:<16} {:>10.1} mo {:>10.1} mo {:>8.1} {:>11.0}",
            est.name, est.person_months, est.duration_months, est.team_size, est.cost_dollars
        );
    }

    println!("{sep}");
    println!("   Note: Basic COCOMO estimates. Actual costs vary by project type,");
    println!("   team experience, tools, and requirements. Adjust --salary for your region.");
    Ok(())
}
