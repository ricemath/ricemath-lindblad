// Run from the repository root with the built .wasm path as the first argument.
import { readFileSync } from 'node:fs';
import { load, LindbladError } from './lindblad.js';

const m = await load(readFileSync(process.argv[2]));
const rho = [0.75, 0, 0, 0, 0, 0, 0.25, 0];
console.log(`destroy_f32: ${m.f32.destroy(3)[10]}`);
console.log(`purity: ${m.f64.purityOf(2, rho)}`);
const ket = m.f64.normalizeKet(2, [3, 0, 4, 0]);
console.log(`normalize: norm = ${ket.norm}, ket = (${ket.out[0]}, ${ket.out[2]})`);
console.log(`expm: ${m.f64.complexExpm(1, [-1, 0], 1)[0]}`);
console.log(`relaxation: excited = ${m.f64.qubitRelaxation(1, 0, 0, rho, 1)[6]}`);
try {
  m.f64.destroy(0);
} catch (error) {
  if (!(error instanceof LindbladError)) throw error;
  console.log(`error: status = ${error.status}, code = ${error.code}, input = ${error.input}, reason = ${error.reason}`);
}
