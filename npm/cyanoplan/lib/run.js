"use strict";
// Runs the native Cyanoplan binary installed with the platform package
// (@cyanoplan/cli-<platform>-<arch>), passing arguments, standard streams
// and the exit code through.

const { spawnSync } = require("node:child_process");
const path = require("node:path");

const exe = process.platform === "win32" ? "cyanoplan.exe" : "cyanoplan";

function locate() {
  if (process.env.CYANOPLAN_BINARY) return process.env.CYANOPLAN_BINARY;
  const pkg = `@cyanoplan/cli-${process.platform}-${process.arch}`;
  try {
    return require.resolve(`${pkg}/bin/${exe}`);
  } catch {
    process.stderr.write(
      `cyanoplan : aucun binaire pour ${process.platform}-${process.arch} (paquet ${pkg} absent).\n` +
        "Réinstalle sans --no-optional / --omit=optional, ou télécharge le binaire sur\n" +
        "https://github.com/orodrigue12/cyanoplan/releases et indique son chemin dans CYANOPLAN_BINARY.\n",
    );
    process.exit(1);
  }
}

module.exports = function run(name) {
  const binary = locate();
  const result = spawnSync(binary, process.argv.slice(2), {
    stdio: "inherit",
    argv0: name,
    windowsHide: true,
  });
  if (result.error) {
    process.stderr.write(`cyanoplan : impossible de lancer ${path.basename(binary)} : ${result.error.message}\n`);
    process.exit(1);
  }
  if (result.signal) {
    process.kill(process.pid, result.signal);
    return;
  }
  process.exit(result.status ?? 1);
};
