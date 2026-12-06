import { LindbladError, STATUS } from "../../wasm/js/lindblad.js";
import type { LindbladModule } from "../../wasm/js/lindblad.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: LindbladModule | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: LindbladModule): void {
  current = value;
}
export function engine(): LindbladModule {
  if (!current) throw new Error("Excel engine is not initialized");
  return current;
}
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof LindbladError)) throw error;
    const code =
      error.status === STATUS.INVALID_INPUT || error.status === STATUS.NO_VALUE
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(code, `${error.input ? `${error.input}: ` : ""}${error.reason}`);
  }
}

export function integer(value: number, name: string, max: number): number {
  if (!Number.isInteger(value) || value < 1 || value > max) {
    throw errorFactory("#NUM!", `${name}: must be an integer in 1..${max}`);
  }
  return value;
}
