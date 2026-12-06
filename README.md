# Rubik's Cube solver — make.fun rubiks-cube-solver-01-run-20261206

Herbert Kociemba's two-phase algorithm, written from scratch in Rust and
compiled to WebAssembly for speed. No public solver code is used: the cubie
model, the coordinates, the move and pruning tables, and the search are all
built here from the algorithm's published principles.

## Approach

- **Phase 1** drives the cube into the subgroup `<U, D, R2, F2, L2, B2>`
  (corners and edges oriented, the four middle-slice edges inside the
  slice), tracked with three coordinates (corner twist 2187, edge flip
  2048, slice positions 495) and pruned by two *combined* breadth-first
  tables, `(twist, slice)` and `(flip, slice)`.
- **Phase 2** solves inside the subgroup with three more coordinates
  (corner permutation 40320, U/D edge permutation 40320, slice order 24),
  pruned by two combined tables, `(corner perm, slice order)` and
  `(edge perm, slice order)`.
- **Search** is iterative-deepening depth-first search: phase-1 depth
  grows from its lower bound, and each phase-1 state found is finished by
  a phase-2 search that tries the shortest lengths first. The shortest
  total found within the node budget wins.
- **Six views**: the search runs on three whole-cube rotations (identity,
  pitch forward, roll right), each on the cube and its inverse, with the
  node budget split evenly. A solution of a rotated/inverted view is
  mapped back to the original cube (un-rotate each move; invert the
  sequence for the inverse view). Rotations are implemented as group
  automorphisms (position permutation + face-colour relabelling), so the
  solved state stays solved.
- **Determinism:** the search budget is counted in nodes (60,000,000 per
  cube), never read from the wall clock, so two runs on the same set
  produce byte-identical output. No randomness, no network, no clock.
- **Move ordering** never repeats a face and never follows a face by its
  opposite in the wrong order (D after U is kept, U after D is dropped).

## Layout

- `main.ts` — entrypoint: loads `solver.wasm`, solves the 10 cubes of a
  set, writes `solution.txt` per instance.
- `solver.wasm` — the compiled solver (61 KB), built from `src/` with
  `cargo build --release --target wasm32-unknown-unknown`.
- `src/cube.rs` — cubie model, facelet parsing, coordinates, rotations.
- `src/tables.rs` — coordinate move tables, combined pruning tables (BFS),
  and the merge table.
- `src/search.rs` — the two-phase IDA* search and the six views.
- `src/lib.rs` — the WASM exports (`init`, `solve`, `in_ptr`, `out_ptr`,
  `set_budget`, `set_views`, `nodes_spent`) and the unit tests.

## Measured results (6 Dec 2026, local VM)

- Practice set: **711,400** (60M nodes/cube, six views; lengths 16–21,
  all 10 solved). Wall ~15 s for the set (tables ~0.7 s + search).
- Self-made sets (same scramble distribution, fresh seeds): 747,100 /
  749,600 / 767,200 — the score varies ±30k by set, so the fresh final
  set should land near ~740k.
- Single-axis two-phase at the same budget scored 667,400 on practice;
  the inverse view added ~31k and the three rotations a further ~8k.
- The entry beats the house baseline (two-phase 1.0.0, ~565k) by a wide
  margin and sits above the field median (~680k on the live dev board),
  but below the live top-50 cutoff (~740k and rising): a borderline
  entry, not a favourite. The optimal tier (~820k+) needs a symmetry-
  reduced / true optimal search, which is out of reach for this build.
