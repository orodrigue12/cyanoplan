// Runs test/suite.ts inside a real editor (Cursor or VS Code) on a fresh
// Cyanoplan project, with a throwaway profile: the user's own editor
// settings and extensions are never touched.
//
//   CYANOPLAN_BIN       binary to test (default: target/debug/cyanoplan)
//   VSCODE_EXECUTABLE   editor executable (default: Cursor or VS Code on macOS)

import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const extension = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const exe = process.platform === "win32" ? ".exe" : "";
const bin = process.env.CYANOPLAN_BIN ?? resolve(extension, `../../target/debug/cyanoplan${exe}`);
const candidates = [
  process.env.VSCODE_EXECUTABLE,
  "/Applications/Visual Studio Code.app/Contents/MacOS/Electron",
  "/Applications/Visual Studio Code.app/Contents/MacOS/Code",
  "/Applications/Cursor.app/Contents/MacOS/Cursor",
].filter(Boolean);
const editor = candidates.find((c) => existsSync(c));
if (!editor) {
  console.error("Aucun éditeur trouvé : indique-le avec VSCODE_EXECUTABLE.");
  process.exit(1);
}

const tmp = mkdtempSync(join(tmpdir(), "cyanoplan-vscode-"));
const project = join(tmp, "projet");
execFileSync(bin, ["init", project, "--name", "Épicerie", "--yes"], { stdio: "ignore" });
const user = join(tmp, "user");
mkdirSync(join(user, "User"), { recursive: true });
writeFileSync(
  join(user, "User", "settings.json"),
  JSON.stringify({
    "cyanoplan.path": bin,
    "security.workspace.trust.enabled": false,
    "update.mode": "none",
    "telemetry.telemetryLevel": "off",
    "extensions.autoCheckUpdates": false,
  }),
);

console.log(`Éditeur : ${editor}\nProjet : ${project}`);
const child = spawn(
  editor,
  [
    project,
    `--extensionDevelopmentPath=${extension}`,
    `--extensionTestsPath=${join(extension, "dist", "test.js")}`,
    `--user-data-dir=${user}`,
    `--extensions-dir=${join(tmp, "extensions")}`,
    "--disable-workspace-trust",
    "--skip-welcome",
    "--skip-release-notes",
    "--new-window",
  ],
  { stdio: "inherit", env: { ...process.env, ELECTRON_RUN_AS_NODE: undefined } },
);
child.on("exit", (code) => {
  rmSync(tmp, { recursive: true, force: true });
  console.log(code === 0 ? "✔ Tests de l'extension réussis" : `✖ Tests de l'extension en échec (${code})`);
  process.exit(code ?? 1);
});
