// Kociemba two-phase tables: coordinate move tables (built by applying the
// six quarter-turns to a cube holding one coordinate), combined pruning
// tables (breadth-first search), and the URtoUL x UBtoDF -> URtoDF merge.

use crate::cube::*;

pub const N_TWIST: usize = 2187;
pub const N_FLIP: usize = 2048;
pub const N_FRTOBR: usize = 11880;
pub const N_SLICE1: usize = 495;
pub const N_SLICE2: usize = 24;
pub const N_URFTODLF: usize = 20160;
pub const N_URTODF: usize = 20160;
pub const N_URTOUL: usize = 1320;
pub const N_UBTODF: usize = 1320;

/// Phase 2's moves: U, U2, U', R2, F2, D, D2, D', L2, B2.
pub const MOVES2: [usize; 10] = [0, 1, 2, 4, 7, 9, 10, 11, 13, 16];

/// Parity of the corner permutation after move m (rows: parity 0, 1).
pub const PARITY_MOVE: [[i32; 18]; 2] = [
    [1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1],
    [0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0],
];

pub struct Tables {
    pub twist_move: Vec<i32>,
    pub flip_move: Vec<i32>,
    pub frtobr_move: Vec<i32>,
    pub urftodlf_move: Vec<i32>,
    pub urtodf_move: Vec<i32>,
    pub urtoul_move: Vec<i32>,
    pub ubtodf_move: Vec<i32>,
    pub merge: Vec<i32>,
    pub slice_twist: Vec<u8>,
    pub slice_flip: Vec<u8>,
    pub slice_urftodlf_parity: Vec<u8>,
    pub slice_urtodf_parity: Vec<u8>,
}

/// Moves allowed after a move of face `last` (6 = no previous move): never
/// the same face twice running, and opposite faces only in the order
/// U D, R L, F B.
pub fn next_faces(last: usize) -> Vec<usize> {
    let mut out = Vec::with_capacity(15);
    for face in 0..6 {
        if last == 6 || (face != last && (last < 3 || face != last - 3)) {
            for p in 0..3 {
                out.push(face * 3 + p);
            }
        }
    }
    out
}

/// Phase-2 moves allowed after a move of face `last`.
pub fn next_faces2(last: usize) -> Vec<usize> {
    MOVES2
        .iter()
        .copied()
        .filter(|&m| last == 6 || {
            let f = m / 3;
            f != last && (last < 3 || f != last - 3)
        })
        .collect()
}

impl Tables {
    pub fn build() -> Tables {
        let twist_move = build_move_table(
            N_TWIST,
            |c, i| twist_set(c, i as i32),
            |c| twist_get(c),
            true,
        );
        let flip_move = build_move_table(
            N_FLIP,
            |c, i| flip_set(c, i as i32),
            |c| flip_get(c),
            false,
        );
        let frtobr_move = build_move_table(
            N_FRTOBR,
            |c, i| perm_index_set(&mut c.ep, 8, 11, true, i as i32),
            |c| perm_index_get(&c.ep, 8, 11, true),
            false,
        );
        let urftodlf_move = build_move_table(
            N_URFTODLF,
            |c, i| perm_index_set(&mut c.cp, 0, 5, false, i as i32),
            |c| perm_index_get(&c.cp, 0, 5, false),
            true,
        );
        let urtodf_move = build_move_table(
            N_URTODF,
            |c, i| perm_index_set(&mut c.ep, 0, 5, false, i as i32),
            |c| perm_index_get(&c.ep, 0, 5, false),
            false,
        );
        let urtoul_move = build_move_table(
            N_URTOUL,
            |c, i| perm_index_set(&mut c.ep, 0, 2, false, i as i32),
            |c| perm_index_get(&c.ep, 0, 2, false),
            false,
        );
        let ubtodf_move = build_move_table(
            N_UBTODF,
            |c, i| perm_index_set(&mut c.ep, 3, 5, false, i as i32),
            |c| perm_index_get(&c.ep, 3, 5, false),
            false,
        );

        // Merge table: URtoUL x UBtoDF -> URtoDF.
        let mut merge = vec![-1i32; 336 * 336];
        {
            let mut a = Cube::solved();
            let mut b = Cube::solved();
            for x in 0..336 {
                for y in 0..336 {
                    a = Cube::solved();
                    b = Cube::solved();
                    perm_index_set(&mut a.ep, 0, 2, false, x as i32);
                    perm_index_set(&mut b.ep, 3, 5, false, y as i32);
                    let mut v = 0i32;
                    for i in 0..12 {
                        if a.ep[i] != -1 {
                            if b.ep[i] != -1 {
                                v = -1;
                                break;
                            }
                            b.ep[i] = a.ep[i];
                        }
                    }
                    merge[x * 336 + y] = if v == -1 {
                        -1
                    } else {
                        perm_index_get(&b.ep, 0, 5, false)
                    };
                }
            }
        }

        let slice_twist = {
            let tw = &twist_move;
            let fr = &frtobr_move;
            bfs_pruning(N_SLICE1 * N_TWIST, 0..18, |i, m| {
                let slice = i % N_SLICE1;
                let twist = i / N_SLICE1;
                (tw[twist * 18 + m] as usize) * N_SLICE1
                    + (fr[(slice * 24) * 18 + m] as usize) / 24
            })
        };
        let slice_flip = {
            let fl = &flip_move;
            let fr = &frtobr_move;
            bfs_pruning(N_SLICE1 * N_FLIP, 0..18, |i, m| {
                let slice = i % N_SLICE1;
                let flip = i / N_SLICE1;
                (fl[flip * 18 + m] as usize) * N_SLICE1
                    + (fr[(slice * 24) * 18 + m] as usize) / 24
            })
        };
        let slice_urftodlf_parity = {
            let cd = &urftodlf_move;
            let fr = &frtobr_move;
            bfs_pruning(N_SLICE2 * N_URFTODLF * 2, MOVES2.iter().copied(), |i, m| {
                let parity = i % 2;
                let slice = (i / 2) % N_SLICE2;
                let c = i / 2 / N_SLICE2;
                ((cd[c * 18 + m] as usize) * N_SLICE2 + (fr[slice * 18 + m] as usize)) * 2
                    + PARITY_MOVE[parity][m] as usize
            })
        };
        let slice_urtodf_parity = {
            let ed = &urtodf_move;
            let fr = &frtobr_move;
            bfs_pruning(N_SLICE2 * N_URTODF * 2, MOVES2.iter().copied(), |i, m| {
                let parity = i % 2;
                let slice = (i / 2) % N_SLICE2;
                let c = i / 2 / N_SLICE2;
                ((ed[c * 18 + m] as usize) * N_SLICE2 + (fr[slice * 18 + m] as usize)) * 2
                    + PARITY_MOVE[parity][m] as usize
            })
        };

        Tables {
            twist_move,
            flip_move,
            frtobr_move,
            urftodlf_move,
            urtodf_move,
            urtoul_move,
            ubtodf_move,
            merge,
            slice_twist,
            slice_flip,
            slice_urftodlf_parity,
            slice_urtodf_parity,
        }
    }

    #[inline]
    pub fn dist1(&self, flip: usize, twist: usize, slice: usize) -> u8 {
        let a = self.slice_flip[flip * N_SLICE1 + slice];
        let b = self.slice_twist[twist * N_SLICE1 + slice];
        if a > b {
            a
        } else {
            b
        }
    }

    #[inline]
    pub fn dist2(&self, urtodf: usize, urftodlf: usize, frtobr: usize, parity: usize) -> u8 {
        let a = self.slice_urtodf_parity[(N_SLICE2 * urtodf + frtobr) * 2 + parity];
        let b = self.slice_urftodlf_parity[(N_SLICE2 * urftodlf + frtobr) * 2 + parity];
        if a > b {
            a
        } else {
            b
        }
    }
}

/// Build a coordinate move table: for each value, set a fresh cube to that
/// coordinate, apply each of the 18 moves in turn (quarter, half, counter),
/// and read the coordinate back.
fn build_move_table(
    size: usize,
    set: impl Fn(&mut Cube, i32),
    get: impl Fn(&Cube) -> i32,
    corners: bool,
) -> Vec<i32> {
    let mut table = vec![0i32; size * 18];
    for i in 0..size {
        let mut cube = Cube::solved();
        set(&mut cube, i as i32);
        for j in 0..6 {
            for k in 0..3 {
                if corners {
                    cube.corner_multiply(&BASIC[j]);
                } else {
                    cube.edge_multiply(&BASIC[j]);
                }
                table[i * 18 + j * 3 + k] = get(&cube);
            }
            // one more quarter turn restores the coordinate for the next face
            if corners {
                cube.corner_multiply(&BASIC[j]);
            } else {
                cube.edge_multiply(&BASIC[j]);
            }
        }
    }
    table
}

/// Breadth-first pruning table: table[0] = 0, every other entry the fewest
/// moves to reach it.
fn bfs_pruning(
    size: usize,
    moves: impl Iterator<Item = usize> + Clone,
    next: impl Fn(usize, usize) -> usize,
) -> Vec<u8> {
    let mut table = vec![255u8; size];
    table[0] = 0;
    let mut queue: Vec<usize> = Vec::with_capacity(size);
    queue.push(0);
    let mut head = 0usize;
    while head < queue.len() {
        let i = queue[head];
        head += 1;
        let d = table[i];
        for m in moves.clone() {
            let j = next(i, m);
            if table[j] == 255 {
                table[j] = d + 1;
                queue.push(j);
            }
        }
    }
    table
}
