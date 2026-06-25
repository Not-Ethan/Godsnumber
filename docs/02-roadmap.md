# Roadmap — Toward Bounds on the 4×4×4 God's Number

The exact 4×4×4 God's number is out of reach (see `01-research-survey.md`). The achievable
goal is **narrowing the gap between a provable lower bound and a provable upper bound**, and
producing **exact diameters for tractable sub-problems** along the way. This roadmap builds
the Rust substrate once, then reuses it for every bound attack.

Each milestone is independently useful and verifiable. We don't proceed to N+1 until N is
tested and correct.

## Stack

- **Language:** Rust (performance-critical search + pattern databases; memory-safe).
- **Layout (planned):** a Cargo workspace —
  - `cube-core` — state representation, moves, metrics (the substrate).
  - `cube-search` — BFS, IDA*, pattern-database heuristics.
  - `cube-bounds` — sub-problem diameter computations + bound drivers.
  - `cube-cli` — scramble/solve/benchmark/diameter commands.
- **Testing:** property tests (move inverses, group-order sanity) + known-diameter
  regression tests (2×2×2 = 11 HTM / 14 QTM) as ground-truth gates.

## Milestones

### M0 — Foundation: cube model + moves + metrics  *(start here)*
- Exact 4×4×4 state representation (centers, wings, corners as separate orbits).
- Move application for all layer turns; pluggable **metric** module (OBTM, BTM, STM, QTM,
  HTM) — the survey shows metric discipline is the #1 correctness hazard.
- Validation: re-derive the state count 7.401×10⁴⁵ from the piece-orbit math; round-trip
  scramble/solve identity tests; move-inverse property tests.
- **Gate:** all of the above green before any search work.

### M1 — Search engine + 2×2×2 ground truth
- Generic BFS (full small-group diameters) and IDA* (single-position optimal solve).
- Run the engine on the **2×2×2** and reproduce the *known* diameters 11 HTM / 14 QTM
  exactly. This validates the whole search + metric stack against published truth.

### M2 — Sub-problem diameters (first real partial results)
- **Centers-only** group: full BFS diameter under each metric.
- **Wing-edges-only** group: diameter / strong bounds.
- These are finite, computable, and *citable* — the first genuine contributions.

### M3 — Reduction solver → a proven upper bound
- Implement a reduction pipeline (centers → pair wings → reduce to 3×3×3 → solve).
- Compute worst-case optimal length **per phase**; sum to a *proven* overall upper bound.
- Target: reproduce, then try to beat, the community-attributed ~57 OBTM upper bound.
- Benchmark average solve length against the TPR solver's ~44 FTM as a sanity oracle.

### M4 — Lower-bound tooling
- Pattern-database lower bounds for arbitrary positions (admissible IDA* heuristics).
- Antipode / hard-position search within tractable subgroups.
- Reproduce the elementary branching-count lower bound exactly, then push beyond folklore.

### M5 — Probabilistic estimation (cross-check)
- Implement Hirata's branching-ratio estimator and the "demigod" vertex-transitive
  averaging method as *independent cross-checks* on the proven bounds.

## Definition of done (per milestone)
1. Code + tests committed to `claude/gods-number-4x4-cubes-sbu29o`.
2. Any numeric result reproducible via a single CLI command.
3. Results that claim to match published values are gated by a regression test.

## Guardrails
- **Metric discipline:** every reported number carries its metric. No bare integers.
- **Proven vs. estimated:** keep the two strictly separated in code, output, and docs.
- **Verify before citing:** re-confirm the ~57 OBTM forum figure against the primary post.
