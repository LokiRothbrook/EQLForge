import js from "@eslint/js";
import tseslint from "typescript-eslint";
import reactHooks from "eslint-plugin-react-hooks";
import globals from "globals";

export default tseslint.config(
  { ignores: ["ui/src/web/engine/**", "ui/dist/**", "ui/dist-web/**", "src-tauri/**", "target/**", "backup/**"] },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  {
    files: ["ui/src/**/*.{ts,tsx}"],
    languageOptions: { globals: { ...globals.browser } },
    plugins: { "react-hooks": reactHooks },
    rules: {
      "react-hooks/rules-of-hooks": "error",
      "react-hooks/exhaustive-deps": "warn",
    },
  },
  {
    // messages to and from the engine worker are untyped JSON
    files: ["ui/src/web/**", "ui/src/platform.ts"],
    rules: { "@typescript-eslint/no-explicit-any": "off" },
  },
);
