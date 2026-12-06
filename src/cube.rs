// Cubie model of the 3x3x3 cube (Kociemba's conventions, as published with the
// two-phase algorithm): corners URF,UFL,ULB,UBR,DFR,DLF,DBL,DRB numbered 0..7;
// edges UR,UF,UL,UB,DR,DF,DL,DB,FR,FL,BL,BR numbered 0..11. A move is
// face*3+power (power 0 = quarter turn, 1 = half, 2 = counter-quarter).

#[derive(Clone, Copy, Debug)]
pub struct Cube {
    pub cp: [i8; 8],
    pub co: [i8; 8],
    pub ep: [i8; 12],
    pub eo: [i8; 12],
}

impl Cube {
    pub fn solved() -> Cube {
        Cube {
            cp: [0, 1, 2, 3, 4, 5, 6, 7],
            co: [0; 8],
            ep: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            eo: [0; 12],
        }
    }

    pub fn is_solved(&self) -> bool {
        for i in 0..8 {
            if self.cp[i] as usize != i || self.co[i] != 0 {
                return false;
            }
        }
        for i in 0..12 {
            if self.ep[i] as usize != i || self.eo[i] != 0 {
                return false;
            }
        }
        true
    }

    /// this = this * m (a quarter-turn face move), corners only.
    pub fn corner_multiply(&mut self, m: &BasicMove) {
        let mut cp = [0i8; 8];
        let mut co = [0i8; 8];
        for to in 0..8 {
            let from = m.cp[to] as usize;
            cp[to] = self.cp[from];
            co[to] = (self.co[from] + m.co[to]) % 3;
        }
        self.cp = cp;
        self.co = co;
    }

    /// this = this * m, edges only.
    pub fn edge_multiply(&mut self, m: &BasicMove) {
        let mut ep = [0i8; 12];
        let mut eo = [0i8; 12];
        for to in 0..12 {
            let from = m.ep[to] as usize;
            ep[to] = self.ep[from];
            eo[to] = (self.eo[from] + m.eo[to]) % 2;
        }
        self.ep = ep;
        self.eo = eo;
    }

    /// Apply move number m (face*3+power).
    pub fn turn(&mut self, m: usize) {
        let face = &BASIC[m / 3];
        for _ in 0..=(m % 3) {
            self.corner_multiply(face);
            self.edge_multiply(face);
        }
    }

    pub fn apply(&mut self, moves: &[u8]) {
        for &m in moves {
            self.turn(m as usize);
        }
    }

    /// Invert the cube in place (cp/ep inverted, orientations negated).
    pub fn invert(&mut self) {
        let mut cp = [0i8; 8];
        let mut co = [0i8; 8];
        for i in 0..8 {
            let p = self.cp[i] as usize;
            cp[p] = i as i8;
            co[p] = (-self.co[i]).rem_euclid(3);
        }
        let mut ep = [0i8; 12];
        let mut eo = [0i8; 12];
        for i in 0..12 {
            let p = self.ep[i] as usize;
            ep[p] = i as i8;
            eo[p] = self.eo[i];
        }
        self.cp = cp;
        self.co = co;
        self.ep = ep;
        self.eo = eo;
    }
}

pub struct BasicMove {
    pub cp: [i8; 8],
    pub co: [i8; 8],
    pub ep: [i8; 12],
    pub eo: [i8; 12],
}

/// The six face quarter-turns U R F D L B (Kociemba's move tables).
pub const BASIC: [BasicMove; 6] = [
    BasicMove {
        cp: [3, 0, 1, 2, 4, 5, 6, 7],
        co: [0, 0, 0, 0, 0, 0, 0, 0],
        ep: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11],
        eo: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    },
    BasicMove {
        cp: [4, 1, 2, 0, 7, 5, 6, 3],
        co: [2, 0, 0, 1, 1, 0, 0, 2],
        ep: [8, 1, 2, 3, 11, 5, 6, 7, 4, 9, 10, 0],
        eo: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    },
    BasicMove {
        cp: [1, 5, 2, 3, 0, 4, 6, 7],
        co: [1, 2, 0, 0, 2, 1, 0, 0],
        ep: [0, 9, 2, 3, 4, 8, 6, 7, 1, 5, 10, 11],
        eo: [0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0],
    },
    BasicMove {
        cp: [0, 1, 2, 3, 5, 6, 7, 4],
        co: [0, 0, 0, 0, 0, 0, 0, 0],
        ep: [0, 1, 2, 3, 5, 6, 7, 4, 8, 9, 10, 11],
        eo: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    },
    BasicMove {
        cp: [0, 2, 6, 3, 4, 1, 5, 7],
        co: [0, 1, 2, 0, 0, 2, 1, 0],
        ep: [0, 1, 10, 3, 4, 5, 9, 7, 8, 2, 6, 11],
        eo: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    },
    BasicMove {
        cp: [0, 1, 3, 7, 4, 5, 2, 6],
        co: [0, 0, 1, 2, 0, 0, 2, 1],
        ep: [0, 1, 2, 11, 4, 5, 6, 10, 8, 9, 3, 7],
        eo: [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 1],
    },
];

// ---------------------------------------------------------------- facelets

pub const FACES: &[u8; 6] = b"URFDLB";

const fn f(face: u8, n: usize) -> usize {
    // face index in "URFDLB" * 9 + (n-1)
    let fi = match face {
        b'U' => 0,
        b'R' => 1,
        b'F' => 2,
        b'D' => 3,
        b'L' => 4,
        _ => 5,
    };
    9 * fi + n - 1
}

pub const CORNER_FACELET: [[usize; 3]; 8] = [
    [f(b'U', 9), f(b'R', 1), f(b'F', 3)],
    [f(b'U', 7), f(b'F', 1), f(b'L', 3)],
    [f(b'U', 1), f(b'L', 1), f(b'B', 3)],
    [f(b'U', 3), f(b'B', 1), f(b'R', 3)],
    [f(b'D', 3), f(b'F', 9), f(b'R', 7)],
    [f(b'D', 1), f(b'L', 9), f(b'F', 7)],
    [f(b'D', 7), f(b'B', 9), f(b'L', 7)],
    [f(b'D', 9), f(b'R', 9), f(b'B', 7)],
];
pub const EDGE_FACELET: [[usize; 2]; 12] = [
    [f(b'U', 6), f(b'R', 2)],
    [f(b'U', 8), f(b'F', 2)],
    [f(b'U', 4), f(b'L', 2)],
    [f(b'U', 2), f(b'B', 2)],
    [f(b'D', 6), f(b'R', 8)],
    [f(b'D', 2), f(b'F', 8)],
    [f(b'D', 4), f(b'L', 8)],
    [f(b'D', 8), f(b'B', 8)],
    [f(b'F', 6), f(b'R', 4)],
    [f(b'F', 4), f(b'L', 6)],
    [f(b'B', 6), f(b'L', 4)],
    [f(b'B', 4), f(b'R', 6)],
];
pub const CORNER_COLOR: [[u8; 3]; 8] = [
    *b"URF", *b"UFL", *b"ULB", *b"UBR", *b"DFR", *b"DLF", *b"DBL", *b"DRB",
];
pub const EDGE_COLOR: [[u8; 2]; 12] = [
    *b"UR", *b"UF", *b"UL", *b"UB", *b"DR", *b"DF", *b"DL", *b"DB", *b"FR", *b"FL", *b"BL", *b"BR",
];

/// The cube a 54-letter facelet string names, or None when it names no cube.
pub fn from_facelets(s: &[u8]) -> Option<Cube> {
    if s.len() != 54 {
        return None;
    }
    for &c in s {
        if !FACES.contains(&c) {
            return None;
        }
    }
    for i in 0..6 {
        if s[9 * i + 4] != FACES[i] {
            return None;
        }
    }
    let c = from_facelets_any(s)?;
    if to_facelets(&c) != s {
        return None;
    }
    Some(c)
}

/// Parse a facelet string without requiring the centres to sit at home:
/// this also accepts a whole-cube rotation of a cube, whose centres have
/// moved. The corner/edge colour sets still identify each cubie, and the
/// orientation follows from where the cubie's U/D colour sits.
pub fn from_facelets_any(s: &[u8]) -> Option<Cube> {
    if s.len() != 54 {
        return None;
    }
    let mut c = Cube::solved();
    let mut seen_c = [false; 8];
    for i in 0..8 {
        let cols = [
            s[CORNER_FACELET[i][0]],
            s[CORNER_FACELET[i][1]],
            s[CORNER_FACELET[i][2]],
        ];
        // the cubie whose three colours are exactly these (any order)
        let mut j: Option<usize> = None;
        for (k, cc) in CORNER_COLOR.iter().enumerate() {
            if cols.contains(&cc[0]) && cols.contains(&cc[1]) && cols.contains(&cc[2]) {
                j = Some(k);
                break;
            }
        }
        let j = j?;
        if seen_c[j] {
            return None;
        }
        seen_c[j] = true;
        c.cp[i] = j as i8;
        // orientation: index of the facelet holding the cubie's U/D colour
        let ud = CORNER_COLOR[j][0];
        let mut k = 0usize;
        while k < 3 && s[CORNER_FACELET[i][k]] != ud {
            k += 1;
        }
        if k == 3 {
            return None;
        }
        c.co[i] = k as i8;
    }
    let mut seen_e = [false; 12];
    for i in 0..12 {
        let a = s[EDGE_FACELET[i][0]];
        let b = s[EDGE_FACELET[i][1]];
        let mut j: Option<usize> = None;
        let mut o = 0i8;
        for (k, ec) in EDGE_COLOR.iter().enumerate() {
            if ec[0] == a && ec[1] == b {
                j = Some(k);
                break;
            }
        }
        if j.is_none() {
            for (k, ec) in EDGE_COLOR.iter().enumerate() {
                if ec[0] == b && ec[1] == a {
                    j = Some(k);
                    o = 1;
                    break;
                }
            }
        }
        let j = j?;
        if seen_e[j] {
            return None;
        }
        seen_e[j] = true;
        c.ep[i] = j as i8;
        c.eo[i] = o;
    }
    Some(c)
}

/// The 54-letter facelet string of a cube.
pub fn to_facelets(c: &Cube) -> [u8; 54] {
    let mut out = [0u8; 54];
    for i in 0..6 {
        out[9 * i + 4] = FACES[i];
    }
    for i in 0..8 {
        for n in 0..3 {
            out[CORNER_FACELET[i][(n + c.co[i] as usize) % 3]] = CORNER_COLOR[c.cp[i] as usize][n];
        }
    }
    for i in 0..12 {
        for n in 0..2 {
            out[EDGE_FACELET[i][(n + c.eo[i] as usize) % 2]] = EDGE_COLOR[c.ep[i] as usize][n];
        }
    }
    out
}

pub fn move_name(m: usize) -> [u8; 2] {
    let face = FACES[m / 3];
    let suffix = match m % 3 {
        0 => b' ',
        1 => b'2',
        _ => b'\'',
    };
    [face, suffix]
}

// ---------------------------------------------------------------- whole-cube rotations
//
// rot 0 = identity; rot 1 = pitch forward (top tips toward the front);
// rot 2 = roll right (top tips toward the right). Each maps a sticker at
// (face, row, col) — rows/cols as seen from outside that face — to a new
// (face, row, col). Derived from the net geometry and verified by test
// (four applications are the identity; a solution of the rotated cube maps
// back to a solution of the original).

fn rot_face(rot: usize, face: usize, r: usize, c: usize) -> (usize, usize, usize) {
    // Derived from 3D coordinates (x=right, y=up, z=front): a facelet's
    // position is U(r,c)=(c-1,1,r-1), D(r,c)=(c-1,-1,1-r),
    // F(r,c)=(c-1,1-r,1), B(r,c)=(1-c,1-r,-1), R(r,c)=(1,1-r,1-c),
    // L(r,c)=(-1,1-r,c-1). Pitch forward is (x,y,z)->(x,-z,y);
    // roll right is (x,y,z)->(y,-x,z).
    match rot {
        1 => match face {
            0 => (2, r, c),         // U -> F
            1 => (1, 2 - c, r),     // R -> R
            2 => (3, r, c),         // F -> D
            3 => (5, 2 - r, 2 - c), // D -> B
            4 => (4, c, 2 - r),     // L -> L
            _ => (0, 2 - r, 2 - c), // B -> U
        },
        2 => match face {
            0 => (1, c, 2 - r),     // U -> R
            1 => (3, c, 2 - r),     // R -> D
            2 => (2, c, 2 - r),     // F -> F
            3 => (4, c, 2 - r),     // D -> L
            4 => (0, c, 2 - r),     // L -> U
            _ => (5, 2 - c, r),     // B -> B
        },
        _ => (face, r, c),
    }
}

/// The cube after whole-cube rotation `rot` (0, 1 or 2), as the group
/// automorphism: the sticker at an old facelet position moves to the rotated
/// position AND its colour is relabelled by the rotation's face map, so the
/// solved state stays solved and the state stays a valid cube (a bare
/// position permutation would move the centres and break parity).
pub fn rotate_cube(c: &Cube, rot: usize) -> Cube {
    if rot == 0 {
        return *c;
    }
    // Face map rho (old face -> new face) for each rotation.
    let rho: [u8; 6] = match rot {
        // pitch forward: U->F, R->R, F->D, D->B, L->L, B->U
        1 => [b'F', b'R', b'D', b'B', b'L', b'U'],
        // roll right: U->R, R->D, F->F, D->L, L->U, B->B
        _ => [b'R', b'D', b'F', b'L', b'U', b'B'],
    };
    let relabel = |letter: u8| -> u8 {
        let i = FACES.iter().position(|&f| f == letter).unwrap();
        rho[i]
    };
    let s = to_facelets(c);
    let mut out = [0u8; 54];
    for face in 0..6 {
        for r in 0..3 {
            for col in 0..3 {
                let (nf, nr, nc) = rot_face(rot, face, r, col);
                out[nf * 9 + nr * 3 + nc] = relabel(s[face * 9 + r * 3 + col]);
            }
        }
    }
    from_facelets(&out).expect("rotation of a valid cube is valid")
}

/// Map a move on the rotated cube (rotation `rot`) back to the move on the
/// original cube: the face the rotation sends to the move's face, same power
/// (a rotation preserves clockwise as seen from outside the face).
pub fn unrotate_move(m: usize, rot: usize) -> usize {
    let face = m / 3;
    let power = m % 3;
    let old = match rot {
        // rho^-1 for pitch-forward: U<-B, R<-R, F<-U, D<-F, L<-L, B<-D
        1 => [5, 1, 0, 2, 4, 3][face],
        // rho^-1 for roll-right: U<-L, R<-U, F<-F, D<-R, L<-D, B<-B
        2 => [4, 0, 2, 1, 3, 5][face],
        _ => face,
    };
    old * 3 + power
}

// ---------------------------------------------------------------- coordinates

pub fn factorial(n: i32) -> i32 {
    let mut r = 1;
    for i in 2..=n {
        r *= i;
    }
    r
}

pub fn cnk(n: i32, k: i32) -> i32 {
    if n < k {
        return 0;
    }
    let mut k = k;
    if k > n / 2 {
        k = n - k;
    }
    let mut s = 1;
    let mut i = n;
    let mut j = 1;
    while i != n - k {
        s *= i;
        s /= j;
        i -= 1;
        j += 1;
    }
    s
}

fn rotate_left(a: &mut [i8], l: usize, r: usize) {
    let t = a[l];
    for i in l..r {
        a[i] = a[i + 1];
    }
    a[r] = t;
}

fn rotate_right(a: &mut [i8], l: usize, r: usize) {
    let t = a[r];
    let mut i = r;
    while i > l {
        a[i] = a[i - 1];
        i -= 1;
    }
    a[l] = t;
}

/// Kociemba's permutation index for the cubies start..=end of the corners or
/// the edges of a (possibly partial, -1 for uninvolved) cube.
pub fn perm_index_get(perm: &[i8], start: i32, end: i32, from_end: bool) -> i32 {
    let max_our = end - start;
    let max_all = perm.len() as i32 - 1;
    let max_b = factorial(max_our + 1);
    let mut our = [0i8; 12];
    for i in 0..=max_our {
        our[i as usize] = -1;
    }
    let mut a = 0i32;
    let mut b = 0i32;
    let mut x = 0i32;
    if from_end {
        for j in (0..=max_all).rev() {
            let p = perm[j as usize] as i32;
            if start <= p && p <= end {
                a += cnk(max_all - j, x + 1);
                our[(max_our - x) as usize] = p as i8;
                x += 1;
            }
        }
    } else {
        for j in 0..=max_all {
            let p = perm[j as usize] as i32;
            if start <= p && p <= end {
                a += cnk(j, x + 1);
                our[x as usize] = p as i8;
                x += 1;
            }
        }
    }
    for j in (0..=max_our).rev() {
        let mut k = 0i32;
        while our[j as usize] as i32 != start + j {
            rotate_left(&mut our, 0, j as usize);
            k += 1;
        }
        b = (j + 1) * b + k;
    }
    a * max_b + b
}

/// Inverse of perm_index_get: set the cubies start..=end of a cube from an
/// index, leaving the others at -1 (the caller starts from a solved cube and
/// only reads this coordinate back).
pub fn perm_index_set(perm: &mut [i8], start: i32, end: i32, from_end: bool, index: i32) {
    let max_our = end - start;
    let max_all = perm.len() as i32 - 1;
    let max_b = factorial(max_our + 1);
    let mut our = [0i8; 12];
    for i in 0..=max_our {
        our[i as usize] = (i + start) as i8;
    }
    let mut b = index % max_b;
    let mut a = index / max_b;
    for j in 0..=max_all {
        perm[j as usize] = -1;
    }
    for j in 1..=max_our {
        let mut k = b % (j + 1);
        b /= j + 1;
        while k > 0 {
            rotate_right(&mut our, 0, j as usize);
            k -= 1;
        }
    }
    let mut x = max_our;
    if from_end {
        for j in 0..=max_all {
            let c = cnk(max_all - j, x + 1);
            if a - c >= 0 {
                perm[j as usize] = our[(max_our - x) as usize];
                a -= c;
                x -= 1;
            }
        }
    } else {
        for j in (0..=max_all).rev() {
            let c = cnk(j, x + 1);
            if a - c >= 0 {
                perm[j as usize] = our[x as usize];
                a -= c;
                x -= 1;
            }
        }
    }
}

pub fn twist_get(c: &Cube) -> i32 {
    let mut v = 0i32;
    for i in 0..7 {
        v = 3 * v + c.co[i] as i32;
    }
    v
}

pub fn twist_set(c: &mut Cube, mut twist: i32) {
    let mut parity = 0i32;
    for i in (0..7).rev() {
        let ori = twist % 3;
        twist /= 3;
        c.co[i] = ori as i8;
        parity += ori;
    }
    c.co[7] = ((3 - (parity % 3)) % 3) as i8;
}

pub fn flip_get(c: &Cube) -> i32 {
    let mut v = 0i32;
    for i in 0..11 {
        v = 2 * v + c.eo[i] as i32;
    }
    v
}

pub fn flip_set(c: &mut Cube, mut flip: i32) {
    let mut parity = 0i32;
    for i in (0..11).rev() {
        let ori = flip % 2;
        flip /= 2;
        c.eo[i] = ori as i8;
        parity += ori;
    }
    c.eo[11] = ((2 - (parity % 2)) % 2) as i8;
}

pub fn corner_parity(c: &Cube) -> i32 {
    let mut s = 0;
    for i in (1..8).rev() {
        for j in (0..i).rev() {
            if c.cp[j] > c.cp[i] {
                s += 1;
            }
        }
    }
    s % 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facelet_roundtrip() {
        let s = b"UUUUUUUUURRRRRRRRRFFFFFFFFFDDDDDDDDDLLLLLLLLLBBBBBBBBB";
        let c = from_facelets(s).unwrap();
        assert!(c.is_solved());
        assert_eq!(&to_facelets(&c)[..], &s[..]);
    }

    #[test]
    fn quarter_turns_are_4_cycles() {
        for f in 0..6 {
            let mut c = Cube::solved();
            for _ in 0..4 {
                c.turn(f * 3);
            }
            assert!(c.is_solved(), "face {f} x4 is not identity");
        }
    }

    #[test]
    fn rotations_are_4_cycles() {
        let mut c = Cube::solved();
        c.apply(&[0, 3, 6, 9, 12, 15, 1, 4]);
        for rot in [1, 2] {
            let mut d = c;
            for _ in 0..4 {
                d = rotate_cube(&d, rot);
            }
            assert_eq!(to_facelets(&d), to_facelets(&c), "rot {rot} x4");
        }
    }

    #[test]
    fn rotation_roundtrip_moves() {
        // A move on the rotated cube maps back to a move on the original.
        let mut c = Cube::solved();
        c.apply(&[0, 5, 9, 2, 14, 7]);
        for rot in [1, 2] {
            let rc = rotate_cube(&c, rot);
            // apply an arbitrary move to the rotated cube, map it back
            for m in [0usize, 3, 7, 10, 13, 17] {
                let mut d = rc;
                d.turn(m);
                let back = unrotate_move(m, rot);
                let mut e = c;
                e.turn(back);
                assert_eq!(
                    to_facelets(&rotate_cube(&e, rot)),
                    to_facelets(&d),
                    "rot {rot} move {m}"
                );
            }
        }
    }

    #[test]
    fn perm_index_roundtrip() {
        // corners 0..5
        for idx in [0, 1, 17, 1234, 20159] {
            let mut c = Cube::solved();
            perm_index_set(&mut c.cp, 0, 5, false, idx);
            assert_eq!(perm_index_get(&c.cp, 0, 5, false), idx, "URFtoDLF {idx}");
        }
        // edges 8..11 from end
        for idx in [0, 1, 99, 5432, 11879] {
            let mut c = Cube::solved();
            perm_index_set(&mut c.ep, 8, 11, true, idx);
            assert_eq!(perm_index_get(&c.ep, 8, 11, true), idx, "FRtoBR {idx}");
        }
        // edges 0..5
        for idx in [0, 7, 1000, 20159] {
            let mut c = Cube::solved();
            perm_index_set(&mut c.ep, 0, 5, false, idx);
            assert_eq!(perm_index_get(&c.ep, 0, 5, false), idx, "URtoDF {idx}");
        }
        // twist / flip
        for idx in [0, 1, 100, 2186] {
            let mut c = Cube::solved();
            twist_set(&mut c, idx);
            assert_eq!(twist_get(&c), idx);
        }
        for idx in [0, 1, 100, 2047] {
            let mut c = Cube::solved();
            flip_set(&mut c, idx);
            assert_eq!(flip_get(&c), idx);
        }
    }
}
