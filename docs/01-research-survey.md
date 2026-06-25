# God's Number for the 4×4×4 Cube — Research Survey

*A grounding survey of the state of the art, compiled to anchor this project. Last
updated 2026-06-25.*

> **Bottom line.** God's number for the 4×4×4 ("Rubik's Revenge") is **not known** in
> any move metric. Unlike the 3×3×3 — proven to be **20 HTM / 26 QTM** in 2010 — the
> 4×4×4 is an open problem, and exact computation is infeasible by any known method.
> What exists instead is: (a) **asymptotic theory** Θ(n²/log n); (b) **proven but loose
> bounds** in the big-cube metrics (best-known upper bound ~57 OBTM); and (c)
> **probabilistic point-estimates** (~48 QTM / ~41 HTM). The realistic goal of any
> "towards God's number" project is to *narrow the gap between a provable lower bound and
> a provable upper bound*, not to pin the exact value.

---

## 1. Why exact computation is infeasible

The 4×4×4 has **≈ 7.401 × 10⁴⁵** distinct reachable configurations — the exact figure is

```
7,401,196,841,564,901,869,874,093,974,498,574,336,000,000,000
```

For comparison, the 3×3×3 has ≈ 4.3 × 10¹⁹ states. The 4×4×4 is therefore about **10²⁶
times larger**. To put that in perspective: the entire 3×3×3 God's-number proof consumed
~35 CPU-years of Google-donated compute to handle 4.3 × 10¹⁹ states via massive symmetry
and coset reduction. Scaling the *same* approach to 10²⁶× more states is not a matter of
waiting for faster hardware — the state set cannot be enumerated, indexed, or stored by
any classical method, and we have no algorithm that optimally solves arbitrary 4×4×4
positions.

> Source: Weed, *Sub-Optimal Multi-Phase Path Planning: A Method for Solving Rubik's
> Revenge* (arXiv:1601.05744, 2016) — states the puzzle "remains to date as an unsolved
> puzzle … we do not have a method or successful categorization to optimally solve every
> one of its approximately 7.401 × 10⁴⁵ possible configurations." The state count is also
> derived group-theoretically in Salkinder (arXiv:2112.08602).

---

## 2. Move metrics (this is critical for 4×4)

On the 3×3×3 only two metrics matter (HTM/FTM and QTM). On big cubes there are **inner
slices**, so a single physical "move" is ambiguous and several conventions coexist. Bounds
are meaningless without naming the metric. The main ones:

| Metric | Abbrev. | A single move is… |
|---|---|---|
| **Outer Block Turn Metric** | OBTM | Any turn of an outer face *or* a contiguous block including the outer face, ±90°/±180°, counts as 1. The most common "official" big-cube metric (WCA-aligned). |
| **Block Turn Metric** | BTM | Any single contiguous block of layers turned together = 1 (slightly more permissive than OBTM). |
| **Single Slice Turn Metric** | STM / SST | Any single layer (outer face *or* a lone inner slice) turned = 1. Inner slices are "cheap" here. |
| **Quarter Turn Metric** | QTM | Only ±90° turns count as 1; a 180° turn = 2. (Applied to whichever layer-definition is in use.) |
| **Half/Face Turn Metric** | HTM / FTM | ±90° and ±180° of a face both = 1. Practical speed-solving solvers usually report **FTM**. |

**Watch out:** the numbers quoted in different sources use *different* metrics —
Hirata uses QTM/HTM, Rokicki's forum bounds are in OBTM/STM/BTM, Weed uses an abstract
distance, and the practical TPR solver reports FTM. **Never compare two bounds without
first reconciling the metric.** A clean metric module (with documented conversions where
they exist) is one of the first things this project should build.

---

## 3. Lower bounds (positions that *require* many moves)

- **Counting / pigeonhole lower bound (asymptotic).** With 6 faces × n layers there are
  O(n) generating moves, so at most (c·n)ᵏ positions are reachable in k moves. Since the
  state space grows like c^(n²), we need k ≥ Ω(n² / log n). This gives the *lower-bound
  half* of the Θ(n²/log n) asymptotic result (Demaine, Demaine, Eisenstat, Lubiw, Winslow,
  ESA 2011, arXiv:1106.5736), re-derived group-theoretically by **Salkinder**
  (arXiv:2112.08602, 2021). **Caveat:** asymptotic results say nothing tight about n = 4
  specifically — they only confirm the *shape* of growth, not a usable constant.

- **Elementary branching count (community).** A direct enumeration: 36 distinct positions
  at depth 1, (36×24)+135 = 999 at depth 2, etc. Extrapolating the branching ratio until
  the running total reaches ~7.4 × 10⁴⁵ gives a *rough* lower bound on the diameter. This
  is the standard "back-of-envelope" lower bound discussed on the speedsolving.com thread
  *"What is God's number on a 4x4 Rubik's cube?"* (a forum estimate near ~32 has
  circulated but is **not** a verified primary-source bound — treat as folklore until
  reproduced).

There is **no published exact antipode / hard-position lower bound** for the full 4×4×4
in the way Rokicki found distance-26 positions for the 3×3×3 QTM. This is an open area.

---

## 4. Upper bounds (algorithms that *guarantee* a solve length)

An upper bound = a solving method that provably finishes within N moves for *every*
position. Best-known concrete results:

- **Rokicki's big-cube upper bounds (Domain of the Cube forum, ~Mar 2015).** The
  best-known *proven* upper bounds for the 4×4×4 in the big-cube metrics:
  - **57 OBTM** (confirmed),
  - **56 STM/SST** (single-slice-turn),
  - **53 BTM** (block-turn).

  These come from Rokicki's reduction-and-coset analysis posted on
  `cubezzz.dyndns.org` (the "Domain of the Cube" forum). **Confidence caveat:** these
  exact figures surfaced via search snippets of that forum; the page returned HTTP 403 on
  direct fetch during this survey, so the numbers are community-attributed to Rokicki and
  widely repeated, but were **not** verbatim-verified here. Re-confirm against the primary
  forum post before citing in any formal write-up.

- **Weed (2016), multi-phase IDA* solver (arXiv:1601.05744).** A *sub-optimal* multi-phase
  planner (IDA* + a hand-defined distance in cube space), modeled on Rokicki et al.'s
  3×3×3 approach, explicitly framed as producing **loose upper bounds**. (Note: a claim
  that this "outperforms human methods" appeared but was *refuted* in verification — do
  not rely on it.)

- **Practical reduction solvers (not bounds, but informative).** `cs0x7f`'s
  **TPR-4x4x4-Solver** (Three-Phase-Reduction + a 3×3×3 min2phase core, based on Tsai's
  8-step method) averages **44.39 moves (FTM)** over 2,000 random scrambles, range 40–47,
  peak at 45. This is a *benchmark average*, **not** a worst-case guarantee — but it shows
  where typical solve lengths sit and is a useful correctness/quality oracle.

---

## 5. Probabilistic point-estimates (predictions, not proofs)

- **Hirata (2024, arXiv:2404.07337).** A modified coupon-collector / branching-ratio model,
  calibrated on the *exactly-known* 2×2×2 and 3×3×3 diameters, predicts the 4×4×4 diameter
  at **≈ 48 QTM / ≈ 41 HTM** (and 5×5×5 at 68 QTM / 58 HTM). Uses
  `diameter ≈ ln N / ln r + ln N / r` with branching ratio r from early-step enumeration
  (excluding "spurious" immediately-redundant turns). **These are predictions, not
  bounds** — the method slightly *over*-estimates HTM on small cubes, and Hirata's own
  repo still lists the 4×4/5×5 God's number as "unknown." Code: `github.com/sohirata/rubik`.

- **Merino & Subercaseaux (2024, arXiv:2501.00144), "A Demigod's Number."** A cheap,
  reproducible *statistical* bound of **36 moves (HTM) for the 3×3×3** (≈ 2× the true value
  20), exploiting that in a vertex-transitive graph the average inter-vertex distance
  (~18.32) is ≤ ½ the diameter. **Important:** the specific claim that this generalizes to
  the 4×4×4 was *refuted* in verification — it is a 3×3×3 result whose extension to big
  cubes is, at best, conjectural. It is, however, an interesting *methodology* to explore
  for the 4×4×4 if paired with a good solver.

---

## 6. What the 3×3×3 proof teaches us

God's number for the 3×3×3 (Rokicki, Kociemba, Davidson, Dethridge, 2010; cube20.org):
**20 HTM**, and **26 QTM** (Rokicki & Davidson). Method: partition the 4.3 × 10¹⁹ states
into ~2 billion cosets of a large subgroup, exploit 48-fold cube symmetry + inverse to cut
the work, and solve each coset to optimality (or near it) with an IDA*/Kociemba two-phase
engine, using huge pattern-database heuristics. ~35 CPU-years on donated Google hardware.

**Transferable ideas for 4×4:** (1) **reduction** — solve centers, then pair edges
("wings"), reducing the 4×4 to an effective 3×3×3; (2) **pattern databases** as admissible
heuristics for IDA*; (3) **symmetry + coset** decomposition. **What does NOT transfer:** the
full coset enumeration — 10²⁶× more states makes the exhaustive part impossible. So the
4×4×4 game is *better bounds*, not a full proof.

---

## 7. Tractable sub-problems (where a project can actually make progress)

These are bounded, finite, and computable — good first targets:

1. **Centers-only group.** The 24 center facelets (4 per face) form a much smaller
   sub-puzzle. Its diameter under various metrics is computable and is a genuine, citable
   partial result.
2. **Wing-edges-only group** (the 24 wing pieces / edge-pairing subproblem).
3. **Reduction-phase optimal lengths.** God's-number-style diameters for each *phase* of a
   reduction solver (e.g., worst-case optimal center-solving, worst-case optimal
   edge-pairing). Summing phase-wise worst cases yields a (loose but *proven*) overall
   upper bound — and tightening each phase tightens the whole.
4. **2×2×2 as a warm-up** (diameter 11 HTM / 14 QTM, fully known) — ideal for validating
   the engine, the metric module, and the BFS/IDA* search end-to-end before scaling.
5. **Coset / subgroup diameters** — pick a subgroup small enough to BFS completely.

A solid, *fast, verified* cube engine + metric module + pattern-database + IDA*/BFS search
is the common substrate for **all** of the above. That is the right thing to build first.

---

## 8. Key people, sources & links

**People:** Tomas Rokicki (3×3 proof; 4×4 big-cube upper bounds), Herbert Kociemba
(two-phase algorithm), Morley Davidson, John Dethridge, Daniel Salkinder (group-theoretic
lower bound), So Hirata (probabilistic estimates), Merino & Subercaseaux ("demigod"),
Chen Shuang / `cs0x7f` (TPR solver), Jaap Scherphuis (Jaap's Puzzle Page).

**Primary / verified sources**

| Source | What it gives | Confidence |
|---|---|---|
| Weed, arXiv:1601.05744 (2016) | State count 7.401×10⁴⁵; multi-phase loose-upper-bound solver | High (verified) |
| Salkinder, arXiv:2112.08602 (2021) | Group order, state count, Ω(n²/log n) lower bound, first law of cubology | High (verified) |
| Demaine et al., arXiv:1106.5736 (ESA 2011) | Θ(n²/log n) asymptotic diameter | High (verified) |
| Hirata, arXiv:2404.07337 (2024) | Probabilistic 48 QTM / 41 HTM estimate; code at github.com/sohirata/rubik | High (verified) — *prediction, not bound* |
| Merino & Subercaseaux, arXiv:2501.00144 (2024) | "Demigod" 36-HTM statistical bound (3×3 only) | High (verified) — *3×3 only* |
| cube20.org | 3×3 God's number 20 HTM / 26 QTM, method | High (verified) |
| cs0x7f/TPR-4x4x4-Solver (GitHub) | Practical FTM solver, 44.39-move average | High (verified) |

**Community / to-verify sources**

| Source | What it gives | Confidence |
|---|---|---|
| `cubezzz.dyndns.org` (Domain of the Cube forum) | 4×4 upper bounds **57 OBTM / 56 STM / 53 BTM** (Rokicki, ~2015) | **Medium — re-verify** (403 on fetch) |
| speedsolving.com thread #35965 | Branching-count lower-bound discussion; folklore ~32 figure | Low — folklore, not primary |
| Jaap's Puzzle Page | Background on metrics & big-cube structure | Reference |

---

## 9. Open questions this project could attack

1. **Concrete proven bounds in OBTM/BTM/STM for n = 4** beyond Rokicki's ~57 OBTM — can
   the upper bound be improved with better reduction + larger pattern DBs?
2. **A real lower bound** for the full 4×4×4 (antipode search / coset arguments), not just
   the asymptotic/folklore estimates.
3. **Phase-wise optimal diameters** (centers-only, edges-only) — fully computable, and
   each is a publishable partial result that also tightens the overall upper bound.
4. **Does the "demigod" vertex-transitive averaging method** yield a usable
   high-confidence 4×4×4 diameter estimate when paired with a modern 4×4 solver?

---

### How to read the numbers (cheat-sheet)

| Quantity | Value | Status |
|---|---|---|
| 4×4×4 state space | 7.401 × 10⁴⁵ | exact |
| 4×4×4 God's number | **unknown** | open problem |
| Best proven upper bound | ~**57 OBTM** / 56 STM / 53 BTM | community-attributed (re-verify) |
| Probabilistic estimate | ~**48 QTM** / ~41 HTM | prediction (Hirata) |
| Asymptotic | Θ(n²/log n) | proven, not tight at n=4 |
| 3×3×3 (reference) | 20 HTM / 26 QTM | proven (2010) |
| 2×2×2 (warm-up) | 11 HTM / 14 QTM | proven |

*All citations above were gathered via a multi-source search with 3-vote adversarial
verification; claims marked "re-verify" or "folklore" did not pass full verification and
should be confirmed against the primary source before formal use.*
