// Given number-form declarations, accept mixed exact inputs and reject number/bigint confusion.
import type { Functions, RatioInput } from '../js/lindblad.js';

declare const functions: Functions;
const ratio: RatioInput = { num: 1n, den: 2n };
const matrix: Float64Array = functions.blochStateRatio(0n, ratio, -1n);
const single: number = functions.purityOfF32(2, matrix);
const integers: Float64Array = functions.blochStateI64(0n, 0n, -1n);
void single;
void integers;
// @ts-expect-error Ratio inputs require bigint parts, not numbers.
functions.thermalStateRatio(2, { num: 1, den: 2 });
// @ts-expect-error Scalar ratio inputs are exact values rather than JavaScript numbers.
functions.blochStateRatio(0, ratio, -1n);
// @ts-expect-error Single precision inputs remain JavaScript numbers.
functions.blochStateF32(0n, 0, -1);
// @ts-expect-error I64 accepts integers rather than ratio objects.
functions.thermalStateI64(2, ratio);
