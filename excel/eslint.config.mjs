import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(
  resolve(process.env.RICEMATH_JS_TOOLS ?? `${homedir()}/.local/share/ricemath-js-tools`, "package.json"),
);
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const root = fileURLToPath(new URL(".", import.meta.url));
export default tseslint.config({
  files: ["excel/src/**/*.ts", "excel/tests/**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: {
    parserOptions: {
      tsconfigRootDir: root,
      projectService: {
        allowDefaultProject: ["tests/*.ts"],
        defaultProject: "tsconfig.json",
      },
      programs: [ts.createProgram({
        rootNames: ["src/engine.ts", "src/functions.ts", "tests/dispatch.test.ts"].map((p) => resolve(root, p)),
        options: { ...ts.readConfigFile(resolve(root, "tsconfig.json"), ts.sys.readFile).config.compilerOptions,
          ...ts.parseJsonConfigFileContent(ts.readConfigFile(resolve(root, "tsconfig.json"), ts.sys.readFile).config, ts.sys, root).options,
          types: ["node"], typeRoots: [resolve(require.resolve("@types/node/package.json"), "../..")], noEmit: true },
      })],
    },
  },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
