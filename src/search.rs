// Herbert Kociemba's two-phase search (iterative deepening, combined pruning
// tables, deterministic node budget — never the wall clock). Phase 1 searches
// to the subgroup <U,D,R2,F2,L2,B2>; for each phase-1 solution, phase 2 is
// searched optimally inside the subgroup. The search keeps the shortest
// solution found within the node budget.

use crate::cube::*;
use crate::tables::*;

pub struct Search<'a> {
    t: &'a Tables,
    path: [u8; 64],
    best: [u8; 64],
    best_len: usize,
    spent: u32,
    budget: u32,
    stop: bool,
    // diagnostics (not used for decisions)
    pub p1_nodes: u64,
    pub p2_nodes: u64,
    pub p2_calls: u64,
    pub g1_states: u64,
    pub max_d1: usize,
    pub total_spent: u32,
    flip0: i32,
    twist0: i32,
    slice0: i32,
    urftodlf0: i32,
    urtoul0: i32,
    ubtodf0: i32,
    frtobr0: i32,
    parity0: i32,
}

impl<'a> Search<'a> {
    pub fn new(t: &'a Tables) -> Search<'a> {
        Search {
            t,
            path: [0; 64],
            best: [0; 64],
            best_len: usize::MAX,
            spent: 0,
            budget: 0,
            stop: false,
            p1_nodes: 0,
            p2_nodes: 0,
            p2_calls: 0,
            g1_states: 0,
            max_d1: 0,
            total_spent: 0,
            flip0: 0,
            twist0: 0,
            slice0: 0,
            urftodlf0: 0,
            urtoul0: 0,
            ubtodf0: 0,
            frtobr0: 0,
            parity0: 0,
        }
    }

    pub fn nodes_spent(&self) -> u32 {
        self.total_spent
    }

    /// Shortest solution found for `cube` within `budget` search nodes.
    /// `views`: 0 = the cube as given; 1 = also its inverse (a solution of
    /// the inverse, reversed and inverted move by move, solves the cube);
    /// 2 = six views: the three whole-cube rotations (identity, pitch
    /// forward, roll right) each with the cube and its inverse. The budget
    /// is split evenly across views, so no view starves the rest.
    pub fn solve_cube(&mut self, cube: &Cube, budget: u32, views: u32) -> Option<Vec<u8>> {
        self.best_len = usize::MAX;
        self.spent = 0;
        self.stop = false;
        self.total_spent = 0;
        // (rotation, invert) pairs per mode
        let mut specs: Vec<(usize, bool)> = Vec::new();
        match views {
            0 => specs.push((0, false)),
            1 => {
                specs.push((0, false));
                specs.push((0, true));
            }
            _ => {
                for rot in [0usize, 1, 2] {
                    specs.push((rot, false));
                    specs.push((rot, true));
                }
            }
        }
        let nviews = specs.len() as u32;
        let per_view = budget / nviews;
        let mut best_moves: Option<Vec<u8>> = None;

        for (rot, inv) in specs {
            let mut vcube = rotate_cube(cube, rot);
            if inv {
                vcube.invert();
            }
            let before = self.best_len;
            self.spent = 0;
            self.budget = per_view;
            self.stop = false;
            if self.search_view(&vcube) && self.best_len < before {
                // Map the view's solution back to the original cube: first
                // invert the sequence when the view was inverted, then
                // un-rotate each move.
                let mut sol: Vec<u8> = Vec::with_capacity(self.best_len);
                if inv {
                    for i in (0..self.best_len).rev() {
                        let m = self.best[i] as usize;
                        sol.push(unrotate_move(m / 3 * 3 + (2 - m % 3), rot) as u8);
                    }
                } else {
                    for i in 0..self.best_len {
                        sol.push(unrotate_move(self.best[i] as usize, rot) as u8);
                    }
                }
                best_moves = Some(sol);
            }
            self.total_spent += self.spent;
        }
        best_moves
    }

    /// Search one view of the cube (iterative deepening on phase 1). Returns
    /// true when this view improved the best solution so far.
    fn search_view(&mut self, cube: &Cube) -> bool {
        let before = self.best_len;
        self.flip0 = flip_get(cube);
        self.twist0 = twist_get(cube);
        self.frtobr0 = perm_index_get(&cube.ep, 8, 11, true);
        self.slice0 = self.frtobr0 / 24;
        self.parity0 = corner_parity(cube);
        self.urftodlf0 = perm_index_get(&cube.cp, 0, 5, false);
        self.urtoul0 = perm_index_get(&cube.ep, 0, 2, false);
        self.ubtodf0 = perm_index_get(&cube.ep, 3, 5, false);
        let mut d1 = 0usize;
        while d1 < self.best_len && !self.stop {
            if d1 > self.max_d1 {
                self.max_d1 = d1;
            }
            self.phase1(
                0,
                d1 as i32,
                self.flip0 as usize,
                self.twist0 as usize,
                self.slice0 as usize,
                6,
            );
            d1 += 1;
        }
        self.best_len < before
    }

    fn phase2(
        &mut self,
        depth: usize,
        togo: i32,
        urtodf: usize,
        urftodlf: usize,
        frtobr: usize,
        parity: usize,
        last: usize,
    ) -> bool {
        self.spent += 1;
        self.p2_nodes += 1;
        if self.spent > self.budget {
            self.stop = true;
            return false;
        }
        if togo == 0 {
            return self.t.dist2(urtodf, urftodlf, frtobr, parity) == 0;
        }
        if self.t.dist2(urtodf, urftodlf, frtobr, parity) as i32 > togo {
            return false;
        }
        for m in next_faces2(last) {
            self.path[depth] = m as u8;
            if self.phase2(
                depth + 1,
                togo - 1,
                self.t.urtodf_move[urtodf * 18 + m] as usize,
                self.t.urftodlf_move[urftodlf * 18 + m] as usize,
                self.t.frtobr_move[frtobr * 18 + m] as usize,
                PARITY_MOVE[parity][m] as usize,
                m / 3,
            ) {
                return true;
            }
            if self.stop {
                return false;
            }
        }
        false
    }

    fn start_phase2(&mut self, d1: usize) {
        self.g1_states += 1;
        let mut urftodlf = self.urftodlf0 as usize;
        let mut frtobr = self.frtobr0 as usize;
        let mut parity = self.parity0 as usize;
        let mut urtoul = self.urtoul0 as usize;
        let mut ubtodf = self.ubtodf0 as usize;
        for i in 0..d1 {
            let m = self.path[i] as usize;
            urftodlf = self.t.urftodlf_move[urftodlf * 18 + m] as usize;
            frtobr = self.t.frtobr_move[frtobr * 18 + m] as usize;
            parity = PARITY_MOVE[parity][m] as usize;
            urtoul = self.t.urtoul_move[urtoul * 18 + m] as usize;
            ubtodf = self.t.ubtodf_move[ubtodf * 18 + m] as usize;
        }
        let urtodf = self.t.merge[urtoul * 336 + ubtodf];
        if urtodf < 0 {
            return;
        }
        let urtodf = urtodf as usize;
        let last = if d1 == 0 { 6 } else { self.path[d1 - 1] as usize / 3 };
        let d2min = self.t.dist2(urtodf, urftodlf, frtobr, parity) as usize;
        let mut d2 = d2min;
        while d1 + d2 < self.best_len {
            self.p2_calls += 1;
            if self.phase2(d1, d2 as i32, urtodf, urftodlf, frtobr, parity, last) {
                self.best[..d1 + d2].copy_from_slice(&self.path[..d1 + d2]);
                self.best_len = d1 + d2;
                return;
            }
            if self.stop {
                return;
            }
            d2 += 1;
        }
    }

    fn phase1(&mut self, depth: usize, togo: i32, flip: usize, twist: usize, slice: usize, last: usize) {
        self.spent += 1;
        self.p1_nodes += 1;
        if self.spent > self.budget {
            self.stop = true;
            return;
        }
        if togo == 0 {
            if self.t.dist1(flip, twist, slice) == 0
                && (depth == 0 || !MOVES2.contains(&(self.path[depth - 1] as usize)))
            {
                self.start_phase2(depth);
            }
            return;
        }
        if self.t.dist1(flip, twist, slice) as i32 > togo {
            return;
        }
        for m in next_faces(last) {
            self.path[depth] = m as u8;
            self.phase1(
                depth + 1,
                togo - 1,
                self.t.flip_move[flip * 18 + m] as usize,
                self.t.twist_move[twist * 18 + m] as usize,
                (self.t.frtobr_move[(slice * 24) * 18 + m] as usize) / 24,
                m / 3,
            );
            if self.stop {
                return;
            }
        }
    }
}
