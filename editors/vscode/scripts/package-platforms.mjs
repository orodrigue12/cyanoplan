// Builds one .vsix per VS Code target, each with the matching binary in bin/.
//
//   node scripts/package-platforms.mjs <binaries> <out>
//
// <binaries>/<rust target>/cyanoplan[.exe] are the release builds; a
// platform whose binary is missing is skipped.
import { execFileSync } from "node:child_process";
import { chmodSync, copyFileSync, existsSync, mkdirSync, readFileSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { platforms } from "../../../npm/scripts/platforms.mjs";

const [binaries, outArg] = process.argv.slice(2);
if (!binaries || !outArg) {
  console.error("usage: node scripts/package-platforms.mjs <binaries> <out>");
  process.exit(2);
}
const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const out = resolve(outArg);
const { version } = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
mkdirSync(out, { recursive: true });

execFileSync("npm", ["run", "bundle"], { cwd: root, stdio: "inherit", shell: process.platform === "win32" });
for (const p of platforms) {
  const exe = p.os === "win32" ? "cyanoplan.exe" : "cyanoplan";
  const source = join(resolve(binaries), p.target, exe);
  if (!existsSync(source)) {
    console.warn(`(ignoré) ${p.target} : ${source} absent`);
    continue;
  }
  for (const target of p.vscode) {
    rmSync(join(root, "bin"), { recursive: true, force: true });
    mkdirSync(join(root, "bin"));
    copyFileSync(source, join(root, "bin", exe));
    chmodSync(join(root, "bin", exe), 0o755);
    const file = join(out, `cyanoplan-${target}-${version}.vsix`);
    execFileSync(
      "npx",
      ["vsce", "package", "--no-dependencies", "--target", target, "--out", file],
      { cwd: root, stdio: "inherit", shell: process.platform === "win32" },
    );
  }
}
rmSync(join(root, "bin"), { recursive: true, force: true });
