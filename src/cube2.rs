//! 2x2x2 cube model (equivalently, the corner orbit of any NxNxN cube).
//!
//! We fix the DBL corner (cubie/slot 6) and generate the group with the three
//! face turns U, R, F — none of which touch slot 6 — which removes the 24-fold
//! whole-cube reorientation. The reachable group then has order
//!     7! * 3^6 = 5040 * 729 = 3_674_160,
//! and every state has a unique index in 0..N_STATES.
//!
//! Slots / cubies (URF=0 UFL=1 ULB=2 UBR=3 DFR=4 DLF=5 DBL=6 DRB=7).

pub const N_STATES: usize = 3_674_160;

/// A move is a corner permutation + orientation deltas.
/// Applying it: new.cp[i] = old.cp[perm[i]]; new.co[i] = (old.co[perm[i]] + ori[i]) % 3.
pub struct Move {
    pub perm: [u8; 8],
    pub ori: [u8; 8],
}

/// Generator U (top face quarter turn): no corner twist.
pub const U: Move = Move { perm: [3, 0, 1, 2, 4, 5, 6, 7], ori: [0, 0, 0, 0, 0, 0, 0, 0] };
/// Generator R (right face quarter turn): alternating twist on slots 0,3,4,7.
pub const R: Move = Move { perm: [4, 1, 2, 0, 7, 5, 6, 3], ori: [2, 0, 0, 1, 1, 0, 0, 2] };
/// Generator F (front face quarter turn): alternating twist on slots 0,1,4,5.
pub const F: Move = Move { perm: [1, 5, 2, 3, 0, 4, 6, 7], ori: [1, 2, 0, 0, 2, 1, 0, 0] };

pub const GENERATORS: [&Move; 3] = [&U, &R, &F];

#[derive(Clone)]
pub struct Cube {
    pub cp: [u8; 8],
    pub co: [u8; 8],
}

impl Cube {
    #[inline]
    pub fn solved() -> Self {
        Cube { cp: [0, 1, 2, 3, 4, 5, 6, 7], co: [0, 0, 0, 0, 0, 0, 0, 0] }
    }

    #[inline]
    pub fn apply(&self, m: &Move) -> Cube {
        let mut r = Cube { cp: [0; 8], co: [0; 8] };
        for i in 0..8 {
            let src = m.perm[i] as usize;
            r.cp[i] = self.cp[src];
            r.co[i] = (self.co[src] + m.ori[i]) % 3;
        }
        r
    }

    /// Unique index in 0..N_STATES.
    #[inline]
    pub fn index(&self) -> usize {
        debug_assert_eq!(self.cp[6], 6, "DBL must stay fixed");
        debug_assert_eq!(self.co[6], 0, "DBL orientation must stay 0");

        // Permutation rank of the 7 movable cubies (slot 6 fixed).
        // Movable slots in order: 0,1,2,3,4,5,7. Cubie ids are {0,1,2,3,4,5,7};
        // remap id 7 -> 6 so we rank a permutation of 0..6.
        let slots = [0usize, 1, 2, 3, 4, 5, 7];
        let mut p = [0u8; 7];
        for (k, &s) in slots.iter().enumerate() {
            let id = self.cp[s];
            p[k] = if id == 7 { 6 } else { id };
        }
        let pr = rank_perm7(&p);

        // Orientation: slots 0..5 are the 6 free trits (slot 7 is determined).
        let mut o = 0usize;
        for s in 0..6 {
            o = o * 3 + self.co[s] as usize;
        }
        pr * 729 + o
    }

    /// Parity of the corner permutation (0 = even, 1 = odd). Used to test
    /// QTM bipartiteness (Mechanism 2): in QTM, parity must equal distance mod 2.
    #[inline]
    pub fn corner_parity(&self) -> u8 {
        let mut inv = 0u32;
        for i in 0..8 {
            for j in (i + 1)..8 {
                if self.cp[i] > self.cp[j] {
                    inv += 1;
                }
            }
        }
        (inv & 1) as u8
    }
}

/// Lehmer-code rank of a permutation of {0..6}. Returns 0..5039.
#[inline]
fn rank_perm7(p: &[u8; 7]) -> usize {
    let mut r = 0usize;
    for i in 0..7 {
        let mut smaller = 0usize;
        for j in (i + 1)..7 {
            if p[j] < p[i] {
                smaller += 1;
            }
        }
        r = r * (7 - i) + smaller;
    }
    r
}
