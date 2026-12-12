// The platforms Cyanoplan is built for: Rust target, npm os/cpu, VS Code targets.
export const platforms = [
  { target: "x86_64-unknown-linux-musl", os: "linux", cpu: "x64", vscode: ["linux-x64", "alpine-x64"] },
  { target: "aarch64-unknown-linux-musl", os: "linux", cpu: "arm64", vscode: ["linux-arm64", "alpine-arm64"] },
  { target: "x86_64-apple-darwin", os: "darwin", cpu: "x64", vscode: ["darwin-x64"] },
  { target: "aarch64-apple-darwin", os: "darwin", cpu: "arm64", vscode: ["darwin-arm64"] },
  { target: "x86_64-pc-windows-msvc", os: "win32", cpu: "x64", vscode: ["win32-x64"] },
  { target: "aarch64-pc-windows-msvc", os: "win32", cpu: "arm64", vscode: ["win32-arm64"] },
];
