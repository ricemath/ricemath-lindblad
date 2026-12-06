import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const view = new DataView(new ArrayBuffer(8));
export function decode(text: string): number[] {
  return text === "-"
    ? []
    : text.split(";").map((hex): number => {
        assert.match(hex, /^[0-9a-f]{16}$/);
        view.setBigUint64(0, BigInt(`0x${hex}`), true);
        return view.getFloat64(0, true);
      });
}
export function bits(values: number[]): string {
  return values.length
    ? values
        .map((value): string => {
          view.setFloat64(0, value, true);
          return view.getBigUint64(0, true).toString(16).padStart(16, "0");
        })
        .join(";")
    : "-";
}
export function fixtures(file: string): Record<string, string>[] {
  const folder = file.startsWith("values") ? "fixtures" : "data";
  const lines = readFileSync(
    new URL(`../../../tests/${folder}/${file}.tsv`, import.meta.url),
    "utf8",
  )
    .split("\n")
    .filter((line): boolean => !!line && !line.startsWith("#"));
  const header = lines.shift()?.split("\t");
  assert.ok(header);
  return lines.map((line): Record<string, string> => {
    const cells = line.split("\t");
    assert.equal(cells.length, header.length);
    return Object.fromEntries(header.map((key, i): [string, string] => [key, cells[i] ?? "-"]));
  });
}
export function results(): string[][] {
  const path = process.env.RICEMATH_LINDBLAD_RESULTS;
  assert.ok(path, "RICEMATH_LINDBLAD_RESULTS must name the native results file");
  const lines = readFileSync(path, "utf8").trimEnd().split("\n");
  const end = lines.pop();
  assert.match(end ?? "", /^END \d+$/);
  assert.equal(lines.length, Number(end?.slice(4)));
  return lines.map((line): string[] => {
    const cells = line.split("\t");
    assert.equal(cells.length, 8);
    assert.equal(cells[0], "R");
    assert.ok(cells[1] === "f64" || cells[1] === "f32");
    return cells;
  });
}
