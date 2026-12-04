import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(
  resolve(process.env.RICEMATH_JS_TOOLS ?? `${homedir()}/.local/share/ricemath-js-tools`, "package.json"),
);
const tseslint = require("typescript-eslint");
const typescript = require("typescript");
const root = dirname(fileURLToPath(import.meta.url));
const program = typescript.createProgram(
  [resolve(root, "src/engine.ts"), resolve(root, "src/functions.ts"), resolve(root, "tests/dispatch.test.ts")],
  {
    ...typescript.readConfigFile(resolve(root, "tsconfig.json"), typescript.sys.readFile).config.compilerOptions,
    ...typescript.getParsedCommandLineOfConfigFile(resolve(root, "tsconfig.json"), {}, {
      ...typescript.sys,
      onUnRecoverableConfigFileDiagnostic: (diagnostic) => { throw new Error(String(diagnostic.messageText)); },
    }).options,
    types: ["node"],
    typeRoots: [require.resolve("@types/node/package.json").replace(/\/node\/package\.json$/, "")],
  },
);
export default tseslint.config(
  {
    files: ["**/*.ts"],
    extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
    languageOptions: { parserOptions: { programs: [program], tsconfigRootDir: root } },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
