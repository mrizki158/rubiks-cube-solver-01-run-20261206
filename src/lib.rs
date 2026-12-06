// WASM entry point: a Kociemba two-phase Rubik's Cube solver.
#![allow(static_mut_refs)]
// The JavaScript side (main.ts) loads solver.wasm, calls init() once, then
// for each cube writes its 54 facelet bytes at in_ptr(), calls solve(), and
// reads that many move numbers (face*3+power) at out_ptr().
// Everything is deterministic: the search is bounded by a node budget, never
// by the wall clock, so two executions write identical bytes.

mod cube;
mod search;
mod tables;

use cube::*;
use search::*;
use tables::*;

static mut TABLES: Option<Tables> = None;
static mut BUDGET: u32 = 4_000_000;
static mut VIEWS: u32 = 1;
static mut LAST_SPENT: u32 = 0;
static mut IN_BUF: [u8; 256] = [0; 256];
static mut OUT_BUF: [u8; 256] = [0; 256];

/// Build the move and pruning tables (once per process).
#[no_mangle]
pub extern "C" fn init() {
    unsafe {
        if TABLES.is_none() {
            TABLES = Some(Tables::build());
        }
    }
}

/// Address of the 256-byte input buffer (54 facelet bytes go here).
#[no_mangle]
pub extern "C" fn in_ptr() -> *mut u8 {
    unsafe { IN_BUF.as_mut_ptr() }
}

/// Address of the 256-byte output buffer (move numbers come back here).
#[no_mangle]
pub extern "C" fn out_ptr() -> *mut u8 {
    unsafe { OUT_BUF.as_mut_ptr() }
}

/// Search nodes allowed per cube (shared across its views).
#[no_mangle]
pub extern "C" fn set_budget(n: u32) {
    unsafe {
        BUDGET = n;
    }
}

/// 0 = the cube as given; 1 = also its inverse.
#[no_mangle]
pub extern "C" fn set_views(n: u32) {
    unsafe {
        VIEWS = n;
    }
}

/// Nodes the last solve spent.
#[no_mangle]
pub extern "C" fn nodes_spent() -> u32 {
    unsafe { LAST_SPENT }
}

/// Solve the cube whose facelets are at in_ptr(): returns the number of
/// moves written at out_ptr(), 0 when the cube is already solved, or -1
/// when the facelets name no cube or no solution was found in budget.
#[no_mangle]
pub extern "C" fn solve() -> i32 {
    unsafe {
        init();
        let t = match TABLES.as_ref() {
            Some(t) => t,
            None => return -1,
        };
        let facelets = &IN_BUF[..54];
        let cube = match from_facelets(facelets) {
            Some(c) => c,
            None => return -1,
        };
        if cube.is_solved() {
            return 0;
        }
        let mut s = Search::new(t);
        match s.solve_cube(&cube, BUDGET, VIEWS) {
            Some(moves) => {
                LAST_SPENT = s.nodes_spent();
                for (i, &m) in moves.iter().enumerate() {
                    OUT_BUF[i] = m;
                }
                moves.len() as i32
            }
            None => -1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::OnceLock;

    fn tables() -> &'static Tables {
        static T: OnceLock<Tables> = OnceLock::new();
        T.get_or_init(Tables::build)
    }

    #[test]
    fn tables_sane() {
        let t = tables();
        // solved cube is at distance 0 in every pruning table
        assert_eq!(t.dist1(0, 0, 0), 0);
        assert_eq!(t.dist2(0, 0, 0, 0), 0);
        // every pruning entry was reached (no 255 left)
        assert!(!t.slice_twist.contains(&255));
        assert!(!t.slice_flip.contains(&255));
        assert!(!t.slice_urftodlf_parity.contains(&255));
        assert!(!t.slice_urtodf_parity.contains(&255));
        // max depths stay in the known two-phase ranges
        assert!(*t.slice_twist.iter().max().unwrap() <= 12);
        assert!(*t.slice_flip.iter().max().unwrap() <= 12);
    }

    #[test]
    fn solves_short_scrambles() {
        let t = tables();
        // a 6-move scramble must come back short (optimal is <= 6)
        let mut c = Cube::solved();
        c.apply(&[0, 3, 6, 9, 12, 15]); // U R F D L B
        let mut s = Search::new(t);
        let sol = s.solve_cube(&c, 200_000, 0).expect("no solution");
        assert!(sol.len() <= 8, "len {} for {:?}", sol.len(), sol);
        let mut check = c;
        check.apply(&sol);
        assert!(check.is_solved());
    }

    #[test]
    fn diagnose_i001() {
        // Practice i001 facelets (par 16). Prints where the node budget goes.
        let t = tables();
        let facelets = b"FUBLURDLRFFDBRUBDRRBURFRLLLFUUFDFUBBRFBDLDLUDLRDBBLUDF";
        let c = from_facelets(facelets).expect("parse");
        let mut s = Search::new(t);
        let sol = s.solve_cube(&c, 10_000_000, 0).expect("no solution");
        let mut check = c;
        check.apply(&sol);
        assert!(check.is_solved());
        eprintln!(
            "i001 len={} spent={} p1={} p2={} p2_calls={} g1={} max_d1={}",
            sol.len(),
            s.nodes_spent(),
            s.p1_nodes,
            s.p2_nodes,
            s.p2_calls,
            s.g1_states,
            s.max_d1
        );
    }

    #[test]
    fn six_views_solve() {
        // Six views (3 rotations x cube/inverse): the mapped-back solution
        // must solve the original cube — this validates the rotation math.
        let t = tables();
        let mut c = Cube::solved();
        c.apply(&[0, 5, 9, 2, 14, 7, 11, 4, 16, 1, 8, 13, 3, 10, 6, 12]);
        let mut s = Search::new(t);
        let sol = s.solve_cube(&c, 3_000_000, 2).expect("no solution");
        let mut check = c;
        check.apply(&sol);
        assert!(check.is_solved(), "six-view solution does not solve: {sol:?}");
    }

    #[test]
    fn solves_practice_i002() {
        // practice i002: scramble length 16, par 14 — here a random
        // 16-move scramble of the same shape instead
        let t = tables();
        let mut c = Cube::solved();
        let scramble = [0, 5, 9, 2, 14, 7, 11, 4, 16, 1, 8, 13, 3, 10, 6, 12];
        c.apply(&scramble);
        let mut s2 = Search::new(t);
        let sol = s2.solve_cube(&c, 3_000_000, 1).expect("no solution");
        let mut check = c;
        check.apply(&sol);
        assert!(check.is_solved(), "solution does not solve: {sol:?}");
        assert!(sol.len() <= 22, "len {} > 22", sol.len());
    }
}
