//! Stage 1 CLI: full BFS of the 2x2x2 group, validating the engine against the
//! known diameters (11 HTM / 14 QTM) and reporting the antipode-structure data
//! that tests Mechanisms 1 & 2 from docs/03-antipode-structure.md.

mod cube2;
mod search;

use search::{bfs, BfsResult, Metric};

fn report(r: &BfsResult) {
    println!("=== 2x2x2  [{}] ===", r.metric.name());
    println!("  states reached : {}", r.reached);
    println!("  diameter       : {}", r.diameter);
    println!("  antipodes      : {} (states at distance {})", r.antipodes, r.diameter);
    println!("  distance distribution:");
    for (d, n) in r.distribution.iter().enumerate() {
        println!("      {:>2} : {}", d, n);
    }
    println!(
        "  corner-parity == distance(mod 2): {:.4}  ({})",
        r.parity_match_fraction,
        if (r.parity_match_fraction - 1.0).abs() < 1e-12 {
            "bipartite — Mechanism 2 holds"
        } else {
            "NOT bipartite — half-turns break parity coloring"
        }
    );
    println!();
}

fn main() {
    let which = std::env::args().nth(1).unwrap_or_else(|| "both".to_string());

    let metrics: Vec<Metric> = match which.as_str() {
        "qtm" => vec![Metric::Qtm],
        "htm" => vec![Metric::Htm],
        _ => vec![Metric::Htm, Metric::Qtm],
    };

    let mut results = Vec::new();
    for m in metrics {
        let r = bfs(m);
        report(&r);
        results.push(r);
    }

    // Self-validation against the published 2x2x2 diameters.
    let mut ok = true;
    for r in &results {
        let expect_reached = cube2::N_STATES;
        if r.reached != expect_reached {
            println!(
                "VALIDATION FAIL [{}]: reached {} != group order {}",
                r.metric.name(),
                r.reached,
                expect_reached
            );
            ok = false;
        }
        let expect_diam = match r.metric {
            Metric::Htm => 11,
            Metric::Qtm => 14,
        };
        if r.diameter != expect_diam {
            println!(
                "VALIDATION FAIL [{}]: diameter {} != known {}",
                r.metric.name(),
                r.diameter,
                expect_diam
            );
            ok = false;
        }
    }
    if ok {
        println!("VALIDATION OK: group order 3,674,160 and diameters match (11 HTM / 14 QTM).");
    } else {
        std::process::exit(1);
    }
}
