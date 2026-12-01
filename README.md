# God’s Number: cube-search experiments

A Rust search project working toward bounds for larger cubes. The implemented demo exhaustively searches the **2×2×2** cube, validates its known diameters, and examines how the move metric changes the shape of the search.

![Search results](demo/preview.png)

[Watch the metric comparison](demo/demo.mp4) · [Complete BFS output](demo/run.txt)

## Run

Requires Rust and Cargo; no external crate dependencies.

```sh
cargo run --release           # HTM and QTM
cargo run --release -- qtm    # quarter-turn metric only
cargo test
```

The engine fixes one corner to remove whole-cube reorientations. It reaches all **3,674,160 canonical states** and checks the known maximum distances:

| Metric | Half-turn cost | Diameter | States at maximum distance |
|---|---:|---:|---:|
| HTM | 1 move | 11 | 2,644 |
| QTM | 2 moves | 14 | 276 |

QTM also preserves the corner-parity / distance-parity relation throughout the search. Half-turns break that relation in HTM.

## Scope

This reproduces known 2×2×2 results; it does not establish a new diameter. The 4×4×4 work remains a research objective, not a solved result. The documents under `docs/` are research notes and plans; their literature survey is a dated working survey, not a maintained statement of current records.

The demo output was generated from source commit `6e63055506fcd8faf661d0e7a8bc40bdbb997ded`; the publication adds presentation material without changing the search engine.
