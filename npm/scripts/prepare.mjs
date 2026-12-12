// Prepares the npm packages for publication.
//
//   node npm/scripts/prepare.mjs <version> <binaries> <out>
//
// <binaries>/<rust target>/cyanoplan[.exe] are the release builds. <out>
// receives one folder per package: cyanoplan (the launcher, which depends on
// every platform package as optional) and cli-<os>-<cpu> (one binary each).
// A platform whose binary is missing is skipped, so the script also works
// locally with only the current platform built.
import { chmodSync, copyFileSync, cpSync, existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { platforms } from "./platforms.mjs";

const [version, binaries, out] = process.argv.slice(2);
if (!version || !binaries || !out) {
  console.error("usage: node npm/scripts/prepare.mjs <version> <binaries> <out>");
  process.exit(2);
}
const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "..", "..");
const common = {
  version,
  license: "MIT",
  homepage: "https://orodrigue12.github.io/cyanoplan/",
  repository: { type: "git", url: "git+https://github.com/orodrigue12/cyanoplan.git" },
  bugs: "https://github.com/orodrigue12/cyanoplan/issues",
};
rmSync(out, { recursive: true, force: true });

const optional = {};
for (const p of platforms) {
  const exe = p.os === "win32" ? "cyanoplan.exe" : "cyanoplan";
  const source = join(binaries, p.target, exe);
  if (!existsSync(source)) {
    console.warn(`(ignoré) ${p.target} : ${source} absent`);
    continue;
  }
  const name = `@cyanoplan/cli-${p.os}-${p.cpu}`;
  const dir = join(out, `cli-${p.os}-${p.cpu}`);
  mkdirSync(join(dir, "bin"), { recursive: true });
  copyFileSync(source, join(dir, "bin", exe));
  chmodSync(join(dir, "bin", exe), 0o755);
  copyFileSync(join(root, "LICENSE"), join(dir, "LICENSE"));
  writeFileSync(
    join(dir, "package.json"),
    JSON.stringify(
      {
        name,
        ...common,
        description: `Binaire Cyanoplan pour ${p.os}-${p.cpu}. Installe le paquet « cyanoplan » plutôt que celui-ci.`,
        os: [p.os],
        cpu: [p.cpu],
        ...(p.os === "linux" ? { libc: ["glibc", "musl"] } : {}),
        files: ["bin", "LICENSE"],
        preferUnplugged: true,
      },
      null,
      2,
    ) + "\n",
  );
  writeFileSync(join(dir, "README.md"), `# ${name}\n\nBinaire de [Cyanoplan](https://www.npmjs.com/package/cyanoplan) pour ${p.os}-${p.cpu}, installé automatiquement par le paquet \`cyanoplan\`.\n`);
  optional[name] = version;
  console.log(`✔ ${name}`);
}

const launcher = join(out, "cyanoplan");
cpSync(join(here, "..", "cyanoplan"), launcher, { recursive: true });
copyFileSync(join(root, "LICENSE"), join(launcher, "LICENSE"));
writeFileSync(
  join(launcher, "package.json"),
  JSON.stringify(
    {
      name: "cyanoplan",
      ...common,
      description: "The Software Design Blueprint Framework : toute la conception de l'application en fichiers texte, avant le code, pour les agents IA.",
      keywords: ["software-design", "uml", "ddd", "traceability", "blueprint", "mcp", "ai-agents"],
      bin: { cyanoplan: "bin/cyanoplan.js", cyano: "bin/cyano.js" },
      files: ["bin", "lib", "LICENSE", "README.md"],
      engines: { node: ">=18" },
      optionalDependencies: optional,
    },
    null,
    2,
  ) + "\n",
);
console.log(`✔ cyanoplan ${version} (${Object.keys(optional).length} plateforme(s))`);
