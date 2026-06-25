# Antipode Structure: What's Known, What's Conjectured

*Theory notes underpinning the lower-bound program. Compiled from the project's design
discussion. Every claim is tagged **[fact]**, **[strong tendency]**, or **[conjecture]**.
The goal is to locate where a real theorem might live and to make the conjectures testable
on tractable sub-puzzles.*

---

## 0. Framing: distance is a property of the position, not the path

**[fact]** Distance-to-solved is a function on **group elements** (positions), not on move
sequences. Superflip has thousands of distinct generating sequences; all yield the same
position and therefore the same distance (20 HTM). So "what sequence creates maximal
distance" is the wrong question — the structure lives in the target **configuration**, and
we study the *antipode set* = the set of maximal-distance positions.

---

## 1. The 3×3×3 antipodes — the surprising empirical picture

- **[fact]** **Superflip** (all 12 edges flipped in place, everything else solved) is the
  archetypal hard position: **distance 20 HTM / 24 QTM**, the first position *proven* to
  need 20 (Reid, 1995). It is invariant under all 48 cube symmetries and is its own inverse
  — essentially the unique non-trivial position with the full symmetry of the cube.
- **[fact]** There are exactly **490,776,036** positions at distance 20 (HTM) — about
  **1 in 88 billion** of all 4.3×10¹⁹ states. The *typical* position is at distance 17–18
  (distance 18 is the mode).
- **[fact]** The **vast majority** of those 490M antipodes have **little or no symmetry**.
  The symmetric ones (superflip & relatives) are a tiny, selection-biased minority — famous
  only because symmetry made them findable and provable decades early.
- **[fact]** There is **no known closed-form characterization** of the distance-20 set. We
  know it by computation, not by structure.

**Takeaway:** at the HTM diameter, hardness is *not* explained by symmetry in aggregate.
This is the fact any "antipode theorem" must be reconciled with.

---

## 2. Why QTM antipodes are symmetric but HTM's are not — two mechanisms

### Mechanism 1 — extremal-set size vs. the symmetry group
- **[fact]** The 48 cube symmetries (×2 with inverse = 96) are distance-preserving
  automorphisms fixing the solved state, so they **permute each distance shell**, including
  the antipode shell.
- **[strong tendency]** If the antipode set is **tiny** (QTM distance-26 set), its elements
  are forced to sit at/near **fixed points** of the symmetry action ⇒ they are highly
  symmetric (superflip-composed-fourspot & relatives). If the antipode set is **huge** (HTM,
  490M), the group merely shatters it into ~5 million generic orbits of size 96 with trivial
  stabilizer ⇒ almost every antipode is asymmetric.

  *So "QTM is symmetric, HTM isn't" is not about the metric being more symmetric — it's that
  a small extremal set is forced onto fixed points and a large one isn't. The only non-rigorous
  step is "small set ⇒ near fixed points."*

### Mechanism 2 — QTM is bipartite, HTM is not  **[fact]**
- A quarter turn is a single 4-cycle on corners = an **odd** permutation ⇒ it flips
  corner-permutation parity. Hence in QTM:

  > (number of moves) ≡ (corner-permutation parity)  (mod 2)

  The QTM Cayley graph is **bipartite**, 2-colored by corner parity; every QTM distance has a
  forced parity (superflip has solved corners = even ⇒ its QTM distance 24 is even, and must
  be).
- A half turn is two 2-cycles on corners = an **even** permutation ⇒ it does *not* flip
  parity. Adding half-turns inserts "diagonal" edges connecting same-color vertices and
  **destroys bipartiteness**. This both *fattens* the antipode shell and *washes out* its
  symmetry. The QTM/HTM contrast is, at bottom, a bipartite graph vs. its non-bipartite
  thickening.

---

## 3. Is there a theorem hiding in the HTM antipodes?

Honest assessment:
- **[fact]** The antipode set is a union of symmetry orbits, closed under inverse.
- **[fact]** Admissible-heuristic lower bound: for any abstraction (quotient) π,
  `d(g) ≥ d_π(π(g))`. So `d(g) ≥ max over abstractions of d_π(g)`. This is the rigorous
  skeleton of the "frustration" intuition and the engine of the lower-bound certificate
  (§6).
- **[conjecture / likely-false-as-stated]** A clean *generating* description ("the
  distance-20 positions are exactly those of form Y") almost certainly does **not** exist in
  low complexity — the 490M-mostly-asymmetric fact is strong evidence against it.
- **[plausible, findable]** *Necessary conditions* ("every antipode satisfies X") may well
  admit theorems even though a full characterization doesn't. This is where to dig.

---

## 4. The 4×4×4 metric grid

Two independent axes (vs. one on the 3×3):

| | **quarter only** | **quarter + half = 1 move** |
|---|---|---|
| **outer face / outer block** | OBQTM | **OBTM / BTM** |
| **single inner slice allowed** | SQTM | **STM (SSTM)** |

The usual quoted big-cube bounds (≈57 OBTM, 56 STM, 53 BTM) are the half-turn-style column;
each has a quarter-turn sibling. The bipartiteness analysis (Mechanism 2) *transfers in form
but may break* — see §5.

---

## 5. Free centers + parity — why the clean 3×3 story breaks  *(the heart of the 4×4 question)*

### Free / indistinguishable centers
- **[fact]** The 24 center facelets (4 per color, indistinguishable within a color) make
  centers **cheap** to solve (many arrangements count as solved). ⇒ 4×4 antipodes are
  probably **not** center-dominated.
- **[fact]** Indistinguishability adds `(S₄)⁶ ≈ 1.9×10⁸` automorphisms on top of the 48,
  acting on the antipode set — a *larger* symmetry group (Mechanism 1 would push toward more
  symmetry), but parity pushes back.
- **[fact]** Even cubes have **no fixed center frame**: whole-cube rotation is a symmetry you
  must quotient (odd cubes have a fixed center cubie = canonical frame).

### Parity — the key 4×4 phenomenon
- **[fact]** On the 3×3, edge-perm parity = corner-perm parity is a *law* (no "single flipped
  edge"). On the 4×4, **wings and free centers absorb permutation parity**, producing the
  visible **OLL parity** (reduced cube shows one flipped edge — impossible on a real 3×3) and
  **PLL parity** (two pairs swapped).
- **[fact]** Parity corrections are **long (~15 moves) and non-parallelizable** — a big fixed
  cost, structurally analogous to superflip's edge-flip frustration.

### Conjectures this generates
- **[conjecture]** The 4×4 has **no clean superflip analogue** — a single wing *cannot* be
  flipped in place (wings have fixed chirality / no in-slot orientation). So the hardest 4×4
  positions are **not** an all-wings-flipped state.
- **[conjecture]** 4×4 antipodes are **`(maximal symmetry) × (worst-case parity)`**:
  globally reduction-frustrated configurations carrying the unavoidable long parity
  correction.
- **[conjecture]** The extra parity freedom **breaks the clean QTM bipartiteness** of the
  3×3 (the parity invariant smears across wings/centers), so even the quarter-turn 4×4
  antipode set is fatter and less symmetric than the 3×3's. *Testable on sub-puzzles.*

---

## 6. Odd vs. even cubes — a real, under-explored distinction

- **[fact]** **Odd** cubes (3×3, 5×5, 7×7) have **fixed center cubies** → a canonical
  orientation frame; parity laws are cleaner; antipodes are frame-anchored, superflip-flavored.
- **[fact]** **Even** cubes (2×2, 4×4, 6×6) have **no fixed frame**, fully free centers, and
  the OLL/PLL-style parity phenomena; antipodes are frame-free and (conjecturally)
  parity-dominated with a larger automorphism group.
- **[fact]** The asymptotic Θ(n²/log n) is far too coarse to see this distinction.
- **[open / no known theorem]** A result separating odd- vs even-cube antipode structure —
  e.g. *"even-cube antipodes always realize worst-case reduction parity"* or *"odd-cube
  antipodes are orientation-frustration in the fixed frame"* — would be genuinely new. This
  is the most promising "theorem-shaped hole."

---

## 7. The certificate (rigorous lower-bound tool)

From §3: for disjoint abstractions (centers, wings, corners) with exact pattern databases,

> d(position) ≥ max( d_centers , d_wings , d_corners )   **[fact, admissible]**

— a table lookup, **no search, no optimality proof**. Sample many deep / structured
positions; the **largest value ever observed is a proven diameter lower bound**. Quality is
capped by abstraction strength, but it is certified and improves monotonically as
abstractions get stronger. This is the M4 engine; the catalogue (§5 conjectures) tells it
*where to look*.

---

## 8. What is actually tractable to compute (reality check)

Full BFS feasibility, honest sizes:

| Sub-puzzle | reachable states | naive full BFS? |
|---|---|---|
| **2×2×2** (= 4×4 corners), one corner fixed | **3,674,160** | ✅ trivial |
| 4×4 **centers only** | 24!/(4!)⁶ ≈ **3.2×10¹⁵** | ❌ needs symmetry + disk/two-bit BFS |
| 4×4 **wings only** | ≈ **10²²–10²³** | ❌ far out of naive reach |
| full 4×4 | 7.4×10⁴⁵ | ❌ (the open problem) |

**Correction to an earlier optimistic claim:** centers-only and wings-only diameters are
**not** first-step tractable — they require symmetry reduction plus disk-based / two-bit BFS
(a real milestone, not a warm-up). What *is* immediately tractable and still tests the theory
is the **2×2×2**: full BFS in QTM and HTM validates the engine against the known diameters
(**11 HTM / 14 QTM**) and lets us check Mechanisms 1 & 2 directly —

1. confirm **QTM bipartite, HTM not** (Mechanism 2),
2. measure antipode-set **sizes** in both metrics (Mechanism 1's premise on a real cube),
3. measure antipode **symmetry stabilizers** (does small-set ⇒ symmetric hold?).

The 2×2×2 has no centers/parity, so it tests the *general* mechanisms but **not** the
4×4-specific parity conjectures (§5) — those wait for the centers/wings work.

---

### Status of each conjecture

| # | Statement | Status | Testable on |
|---|---|---|---|
| M1 | small antipode set ⇒ symmetric positions | strong tendency | 2×2×2 now; 3×3 known |
| M2 | QTM bipartite, HTM not | **fact** (provable) | 2×2×2 now (confirm) |
| C1 | no clean 4×4 superflip analogue | conjecture | centers/wings later |
| C2 | 4×4 antipodes = max-symmetry × worst-parity | conjecture | catalogue + PDB later |
| C3 | parity breaks 4×4 QTM bipartiteness | conjecture | reduced sub-puzzles later |
| O1 | odd vs even antipode-structure theorem | open | research |
