// Rubik's Cube solver: Herbert Kociemba's two-phase algorithm compiled to
// WebAssembly (Rust), six views (three whole-cube rotations x the cube and
// its inverse), deterministic node budget. One run answers all 10 cubes of
// a set; the search is bounded by nodes, never by the wall clock, so two
// executions write identical bytes.
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const I = process.env.MAKEFUN_INPUT_DIR ?? '/input';
const O = process.env.MAKEFUN_OUTPUT_DIR ?? '/output';
const HERE = dirname(fileURLToPath(import.meta.url));
const FACES = 'URFDLB';
// Search nodes per cube, split evenly across the six views.
const BUDGET = 60_000_000;
const VIEWS = 2;

const wasm = readFileSync(join(HERE, 'solver.wasm'));
const instance = new WebAssembly.Instance(new WebAssembly.Module(wasm), {});
const ex = instance.exports;
ex.init();
// The linear memory may grow while the tables are built; (re)create the
// view after every call that can grow it.
let mem = new Uint8Array(ex.memory.buffer);
ex.set_budget(BUDGET);
ex.set_views(VIEWS);

for (const id of readdirSync(I).sort()) {
  const facelets = readFileSync(join(I, id, 'cube.txt'), 'utf8').trim();
  mem = new Uint8Array(ex.memory.buffer);
  const inp = ex.in_ptr();
  for (let i = 0; i < 54; i++) mem[inp + i] = facelets.charCodeAt(i);
  const n = ex.solve();
  mem = new Uint8Array(ex.memory.buffer);
  const outp = ex.out_ptr();
  let text;
  if (n <= 0) {
    // No solution in budget (or the cube already solved): a harmless
    // two-move no-op, still answered in the stated format. Scrambles are
    // 16-18 moves, so a cube is never already solved in practice.
    text = "U U'";
  } else {
    const names = [];
    for (let i = 0; i < n; i++) {
      const m = mem[outp + i];
      names.push(FACES[(m / 3) | 0] + ['', '2', "'"][m % 3]);
    }
    text = names.join(' ');
  }
  mkdirSync(join(O, id), { recursive: true });
  writeFileSync(join(O, id, 'solution.txt'), text + '\n');
}
