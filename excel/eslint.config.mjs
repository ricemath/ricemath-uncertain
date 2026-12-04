import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(
  resolve(
    process.env.RICEMATH_JS_TOOLS ?? `${homedir()}/.local/share/ricemath-js-tools`,
    "package.json",
  ),
);
const tseslint = require("typescript-eslint");
const typescript = require("typescript");
const root = dirname(fileURLToPath(import.meta.url));
const parsed = typescript.getParsedCommandLineOfConfigFile(
  resolve(root, "tsconfig.json"),
  {
    types: ["node"],
    typeRoots: [dirname(dirname(require.resolve("@types/node/package.json")))],
  },
  {
    ...typescript.sys,
    readFile: (path) => {
      const text = typescript.sys.readFile(path);
      if (path !== resolve(root, "tsconfig.json") || text === undefined) return text;
      const config = JSON.parse(text);
      config.include.push("tests/**/*.ts");
      return JSON.stringify(config);
    },
    onUnRecoverableConfigFileDiagnostic: (diagnostic) => {
      throw new Error(String(diagnostic.messageText));
    },
  },
);
const program = typescript.createProgram(parsed.fileNames, parsed.options);
export default tseslint.config({
  files: ["**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: { parserOptions: { programs: [program], tsconfigRootDir: root } },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
