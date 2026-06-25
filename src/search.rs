//! Full breadth-first search over the 2x2x2 group, with the analyses that test
//! the antipode-structure mechanisms (see docs/03-antipode-structure.md).

use crate::cube2::{Cube, GENERATORS, N_STATES};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    /// Quarter-turn metric: only +-90 turns count as one move.
    Qtm,
    /// Half-turn metric: +-90 and 180 turns each count as one move.
    Htm,
}

impl Metric {
    pub fn name(&self) -> &'static str {
        match self {
            Metric::Qtm => "QTM",
            Metric::Htm => "HTM",
        }
    }
    /// Which powers of each generator are unit moves.
    /// QTM: 1 and 3 (= the inverse). HTM: 1, 2, 3.
    fn powers(&self) -> &'static [u8] {
        match self {
            Metric::Qtm => &[1, 3],
            Metric::Htm => &[1, 2, 3],
        }
    }
}

pub struct BfsResult {
    pub metric: Metric,
    pub reached: usize,
    pub diameter: u8,
    pub distribution: Vec<u64>, // distribution[d] = #states at distance d
    pub antipodes: u64,         // #states at the diameter
    /// Fraction of states whose corner-parity equals distance mod 2.
    /// Mechanism 2 predicts exactly 1.0 for QTM (bipartite) and < 1.0 for HTM.
    pub parity_match_fraction: f64,
}

pub fn bfs(metric: Metric) -> BfsResult {
    let mut dist = vec![255u8; N_STATES];
    let powers = metric.powers();

    let start = Cube::solved();
    dist[start.index()] = 0;

    let mut frontier: Vec<Cube> = vec![start];
    let mut reached = 1usize;
    let mut distribution: Vec<u64> = vec![1];
    let mut parity_match: u64 = 1; // solved: parity 0 == dist 0
    let mut d: u8 = 0;

    while !frontier.is_empty() {
        let mut next: Vec<Cube> = Vec::new();
        let nd = d + 1;
        for cube in &frontier {
            for gen in GENERATORS {
                // Apply the generator repeatedly; emit the powers this metric counts.
                let mut c = cube.apply(gen);
                let mut t = 1u8;
                loop {
                    if powers.contains(&t) {
                        let idx = c.index();
                        if dist[idx] == 255 {
                            dist[idx] = nd;
                            if c.corner_parity() == nd & 1 {
                                parity_match += 1;
                            }
                            next.push(c.clone());
                        }
                    }
                    if t == 3 {
                        break;
                    }
                    c = c.apply(gen);
                    t += 1;
                }
            }
        }
        if next.is_empty() {
            break;
        }
        reached += next.len();
        distribution.push(next.len() as u64);
        frontier = next;
        d = nd;
    }

    let antipodes = *distribution.last().unwrap();
    BfsResult {
        metric,
        reached,
        diameter: d,
        distribution,
        antipodes,
        parity_match_fraction: parity_match as f64 / reached as f64,
    }
}
