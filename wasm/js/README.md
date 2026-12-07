# @ricemath/lindblad

The Lindblad master equation library ricemath-lindblad as a WebAssembly module (`lindblad.wasm`)
with a plain JavaScript wrapper. The wrapper computes nothing: every value comes from the module.

## Install

```sh
npm install @ricemath/lindblad
```

Node 22 or later. In a browser, `load()` fetches `lindblad.wasm` next to `lindblad.js`.

## Example (Node)

```js
import { load, LindbladError } from '@ricemath/lindblad';

const m = await load(); // no argument: loads the packaged lindblad.wasm
const rho = [0.75, 0, 0, 0, 0, 0, 0.25, 0]; // 2x2 density matrix, interleaved re/im
console.log(`purity: ${m.f64.purityOf(2, rho)}`);
try {
  m.f64.destroy(0);
} catch (error) {
  if (error instanceof LindbladError) console.log(error.code, error.input);
}
```

`load(bytes)` with your own module bytes or a compiled `WebAssembly.Module` also works.

## Documentation

The functions, the buffer layout and the errors:
[docs/wasm.md](https://github.com/ricemath/ricemath-lindblad-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
