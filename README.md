# Godsnumber — Toward God's Number for the 4×4×4 Cube

A research project working **toward** bounding God's number (the diameter of the
configuration/Cayley graph) for the 4×4×4 "Rubik's Revenge" cube.

## The honest scope

God's number for the 4×4×4 is an **open problem** and computing it *exactly* is infeasible:
the cube has **≈ 7.401 × 10⁴⁵** states (~10²⁶× the 3×3×3, whose proof already took ~35
CPU-years). No known method optimally solves arbitrary 4×4×4 positions.

So "toward God's number" here means the realistic, achievable goal:

- **tighten the upper bound** (a solver that provably finishes in ≤ N moves), and
- **tighten the lower bound** (positions/arguments forcing many moves), and
- **compute exact diameters of tractable sub-problems** (centers-only, edges-only, 2×2×2),

all with strict **move-metric discipline** (OBTM / BTM / STM / QTM / HTM — the numbers are
meaningless without naming the metric).

## Current best knowledge (see [`docs/01-research-survey.md`](docs/01-research-survey.md))

| Quantity | Value | Status |
|---|---|---|
| 4×4×4 state space | 7.401 × 10⁴⁵ | exact |
| 4×4×4 God's number | **unknown** | open |
| Best proven upper bound | ~57 OBTM (Rokicki, community-attributed) | re-verify |
| Probabilistic estimate | ~48 QTM / ~41 HTM (Hirata 2024) | prediction, not a bound |
| 3×3×3 (reference) | 20 HTM / 26 QTM | proven (2010) |

## Documents

- **[`docs/01-research-survey.md`](docs/01-research-survey.md)** — cited survey of the state
  of the art: state space, metrics, known bounds, methods, sources.
- **[`docs/02-roadmap.md`](docs/02-roadmap.md)** — the planned Rust implementation path,
  from cube engine to bound computations.

## Stack

Rust (Cargo workspace, planned). The first deliverable is the cube engine + metric module
(milestone **M0** in the roadmap), validated against the fully-known 2×2×2 (diameter 11 HTM
/ 14 QTM) before any heavy search work.

## Building & running

```sh
cargo build --release
./target/release/gn          # both metrics
./target/release/gn qtm      # quarter-turn only
```

The binary runs a full BFS of the 2×2×2 group and self-validates against the known
diameters (11 HTM / 14 QTM) and group order (3,674,160).

## Status

- ✅ Research survey (`docs/01`), roadmap (`docs/02`), antipode theory (`docs/03`).
- ✅ **Stage 1 — 2×2×2 full-BFS engine**, validated: group order **3,674,160**, diameters
  **11 HTM / 14 QTM**. Empirically confirms two antipode-structure predictions:
  - **Mechanism 2 (bipartiteness):** QTM corner-parity == distance mod 2 holds for
    **100.00%** of states (bipartite); HTM only **50.06%** (half-turns break it).
  - **Mechanism 1 premise:** QTM antipode set is much smaller (**276** at distance 14)
    than HTM's (**2644** at distance 11).
- ⏭️ Next: per-antipode symmetry-stabilizer analysis (quantify Mechanism 1), then the
  symmetry-reduced / disk-based BFS needed for the 4×4 centers orbit.
