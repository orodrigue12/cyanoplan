// Cyanoplan for VS Code and Cursor: a thin client of `cyanoplan lsp`, plus
// the commands of the command line and a side view of the design layers.

import { execFile, spawn, ChildProcess } from "node:child_process";
import { existsSync } from "node:fs";
import * as path from "node:path";
import * as vscode from "vscode";
import { LanguageClient, LanguageClientOptions, ServerOptions } from "vscode-languageclient/node";
import { DesignTree, Design } from "./design";

let client: LanguageClient | undefined;
let preview: ChildProcess | undefined;
let output: vscode.LogOutputChannel;

/** Element types of `cyanoplan add`, in design order. */
export const TYPES: { id: string; label: string }[] = [
  { id: "obj", label: "Objectif (OBJ)" },
  { id: "per", label: "Persona (PER)" },
  { id: "exi", label: "Exigence fonctionnelle (EXI)" },
  { id: "enf", label: "Exigence non fonctionnelle (ENF)" },
  { id: "evt", label: "Événement du domaine (EVT)" },
  { id: "rg", label: "Règle de gestion (RG)" },
  { id: "uc", label: "Cas d'utilisation (UC)" },
  { id: "ent", label: "Entité (ENT)" },
  { id: "adr", label: "Décision d'architecture (ADR)" },
  { id: "ecr", label: "Écran (ECR)" },
];

/** Path of the `cyanoplan` binary: the setting, or the one in PATH. */
/** Binary shipped inside the platform-specific package, if any. */
let bundled: string | undefined;

/** The `cyanoplan.path` setting, else the bundled binary, else `cyanoplan` from the PATH. */
function binary(): string {
  const configured = vscode.workspace.getConfiguration("cyanoplan").get<string>("path", "").trim();
  return configured || bundled || "cyanoplan";
}

interface Run {
  code: number;
  stdout: string;
}

/** Runs the command line; its output goes to the « Cyanoplan » channel. */
function cli(args: string[], cwd?: string): Promise<Run> {
  return new Promise((resolve) => {
    output.appendLine(`$ cyanoplan ${args.join(" ")}`);
    execFile(binary(), args, { cwd, maxBuffer: 16 * 1024 * 1024 }, (error, stdout, stderr) => {
      output.append(stdout);
      if (stderr) {
        output.append(stderr);
      }
      const code = error ? (typeof error.code === "number" ? error.code : 127) : 0;
      if (code === 127 || (error && (error as NodeJS.ErrnoException).code === "ENOENT")) {
        missingBinary();
        resolve({ code: 127, stdout });
        return;
      }
      resolve({ code, stdout });
    });
  });
}

function missingBinary(): void {
  void vscode.window
    .showErrorMessage(
      `Cyanoplan : le binaire « ${binary()} » est introuvable. Installe Cyanoplan ou indique son chemin dans le réglage cyanoplan.path.`,
      "Ouvrir le réglage",
    )
    .then((choice) => {
      if (choice) {
        void vscode.commands.executeCommand("workbench.action.openSettings", "cyanoplan.path");
      }
    });
}

/** Folder of the design project: the one with `cyanoplan.json`. */
async function projectRoot(): Promise<string | undefined> {
  const design = await currentDesign();
  if (design?.root) {
    return vscode.Uri.parse(design.root).fsPath;
  }
  const found = await vscode.workspace.findFiles("**/cyanoplan.json", "**/node_modules/**", 1);
  return found[0] ? path.dirname(found[0].fsPath) : undefined;
}

async function currentDesign(): Promise<Design | undefined> {
  if (!client) {
    return undefined;
  }
  try {
    return (await client.sendRequest<Design | null>("cyanoplan/design", {})) ?? undefined;
  } catch {
    return undefined;
  }
}

/** Runs a command on the project and reports how it went. */
async function onProject(args: string[], success: string, failure: string): Promise<number> {
  const root = await projectRoot();
  if (!root) {
    void vscode.window.showWarningMessage("Cyanoplan : aucun projet (cyanoplan.json) dans les dossiers ouverts.");
    return 1;
  }
  const run = await cli([...args, root], root);
  if (run.code === 0) {
    void vscode.window.showInformationMessage(success);
  } else if (run.code !== 127) {
    output.show(true);
    void vscode.window.showErrorMessage(failure);
  }
  return run.code;
}

async function init(): Promise<number> {
  const folder = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath;
  const picked = await vscode.window.showOpenDialog({
    canSelectFolders: true,
    canSelectFiles: false,
    defaultUri: folder ? vscode.Uri.file(folder) : undefined,
    openLabel: "Créer la conception ici",
  });
  const dir = picked?.[0]?.fsPath;
  if (!dir) {
    return 1;
  }
  const name = await vscode.window.showInputBox({ prompt: "Nom du projet", value: path.basename(dir) });
  if (!name) {
    return 1;
  }
  const profiles = [
    { label: "web", description: "Application web (modèle complet)" },
    { label: "mobile", description: "Application mobile" },
    { label: "api", description: "API / back-end, sans couche UX/UI" },
    { label: "saas", description: "SaaS multi-locataire" },
    { label: "entreprise", description: "Système d'entreprise (habilitations, audit)" },
  ];
  const profile = await vscode.window.showQuickPick(profiles, { placeHolder: "Profil du projet" });
  if (!profile) {
    return 1;
  }
  const run = await cli(["init", dir, "--name", name, "--profile", profile.label, "--yes"]);
  if (run.code === 0) {
    void vscode.window.showInformationMessage(`Conception « ${name} » créée dans ${dir}.`);
  }
  return run.code;
}

/** `cyanoplan add`: type, then title; opens the new element. */
async function add(type?: string, title?: string): Promise<number> {
  const root = await projectRoot();
  if (!root) {
    void vscode.window.showWarningMessage("Cyanoplan : aucun projet (cyanoplan.json) dans les dossiers ouverts.");
    return 1;
  }
  const kind = type ?? (await vscode.window.showQuickPick(TYPES, { placeHolder: "Type d'élément" }))?.id;
  if (!kind) {
    return 1;
  }
  const name = title ?? (await vscode.window.showInputBox({ prompt: "Titre de l'élément" }));
  if (!name) {
    return 1;
  }
  const run = await cli(["add", kind, name, root], root);
  if (run.code !== 0) {
    if (run.code !== 127) {
      output.show(true);
    }
    return run.code;
  }
  const id = /\b[A-Z]{2,3}-\d+\b/.exec(run.stdout)?.[0];
  if (id) {
    // Wait for the server to see the new files, then open the definition.
    for (let i = 0; i < 20; i++) {
      const design = await currentDesign();
      const element = design?.layers.flatMap((l) => l.elements).find((e) => e.id === id);
      if (element?.location) {
        const doc = await vscode.workspace.openTextDocument(vscode.Uri.parse(element.location.uri));
        const line = element.location.range.start.line;
        await vscode.window.showTextDocument(doc, { selection: new vscode.Range(line, 0, line, 0) });
        break;
      }
      await new Promise((r) => setTimeout(r, 150));
    }
    void vscode.window.showInformationMessage(`${id} ajouté. Complète-le, puis régénère la matrice.`);
  }
  return 0;
}

async function startPreview(): Promise<string | undefined> {
  const root = await projectRoot();
  if (!root) {
    return undefined;
  }
  stopPreview();
  const child = spawn(binary(), ["serve", root, "--port", "0"], { cwd: root });
  preview = child;
  const url = await new Promise<string | undefined>((resolve) => {
    let seen = "";
    const timer = setTimeout(() => resolve(undefined), 15000);
    child.stdout.on("data", (data: Buffer) => {
      seen += data.toString();
      output.append(data.toString());
      const match = /http:\/\/127\.0\.0\.1:\d+\//.exec(seen);
      if (match) {
        clearTimeout(timer);
        resolve(match[0]);
      }
    });
    child.on("error", () => {
      clearTimeout(timer);
      missingBinary();
      resolve(undefined);
    });
    child.on("exit", () => {
      clearTimeout(timer);
      resolve(undefined);
    });
  });
  if (!url) {
    stopPreview();
    return undefined;
  }
  await vscode.commands.executeCommand("simpleBrowser.show", url);
  return url;
}

function stopPreview(): void {
  preview?.kill();
  preview = undefined;
}

function startClient(context: vscode.ExtensionContext, tree: DesignTree, status: vscode.StatusBarItem): void {
  const serverOptions: ServerOptions = { command: binary(), args: ["lsp"] };
  const clientOptions: LanguageClientOptions = {
    documentSelector: [
      { scheme: "file", pattern: "**/docs/**" },
      { scheme: "file", pattern: "**/cyanoplan.json" },
    ],
    synchronize: {
      fileEvents: vscode.workspace.createFileSystemWatcher("**/{cyanoplan.json,docs/**}"),
    },
    outputChannel: output,
  };
  client = new LanguageClient("cyanoplan", "Cyanoplan", serverOptions, clientOptions);
  client.onNotification("cyanoplan/changed", (counts: { errors: number; warnings: number }) => {
    status.text =
      counts.errors + counts.warnings === 0
        ? "$(pass) Cyanoplan"
        : `$(error) ${counts.errors} $(warning) ${counts.warnings} Cyanoplan`;
    status.tooltip =
      counts.errors + counts.warnings === 0
        ? "Conception cohérente et traçable"
        : `${counts.errors} erreur(s), ${counts.warnings} avertissement(s) dans la conception`;
    status.show();
    tree.refresh();
  });
  context.subscriptions.push({ dispose: () => void client?.stop() });
  client.start().catch(() => missingBinary());
}

export interface Api {
  design: () => Promise<Design | undefined>;
  ready: () => Promise<void>;
}

export function activate(context: vscode.ExtensionContext): Api {
  const shipped = path.join(context.extensionPath, "bin", process.platform === "win32" ? "cyanoplan.exe" : "cyanoplan");
  bundled = existsSync(shipped) ? shipped : undefined;
  output = vscode.window.createOutputChannel("Cyanoplan", { log: true });
  const tree = new DesignTree(currentDesign);
  const status = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Left, 10);
  status.command = "workbench.actions.view.problems";
  status.text = "$(sync~spin) Cyanoplan";
  void vscode.commands.executeCommand("setContext", "cyanoplan.active", true);

  context.subscriptions.push(
    output,
    status,
    vscode.window.registerTreeDataProvider("cyanoplan.design", tree),
    vscode.commands.registerCommand("cyanoplan.init", init),
    vscode.commands.registerCommand("cyanoplan.add", add),
    vscode.commands.registerCommand("cyanoplan.check", () =>
      onProject(["check"], "Cyanoplan : conception sans erreur.", "Cyanoplan : la conception a des erreurs (voir la sortie)."),
    ),
    vscode.commands.registerCommand("cyanoplan.trace", () =>
      onProject(["trace"], "Cyanoplan : matrice de traçabilité à jour.", "Cyanoplan : la matrice n'a pas pu être régénérée."),
    ),
    vscode.commands.registerCommand("cyanoplan.guard", () =>
      onProject(["guard"], "Cyanoplan : garde passée.", "Cyanoplan : garde refusée (voir la sortie)."),
    ),
    vscode.commands.registerCommand("cyanoplan.status", async () => {
      const code = await onProject(["status"], "", "Cyanoplan : avancement indisponible.");
      output.show(true);
      return code;
    }),
    vscode.commands.registerCommand("cyanoplan.export", () =>
      onProject(["export"], "Cyanoplan : site exporté dans site/.", "Cyanoplan : l'export a échoué (voir la sortie)."),
    ),
    vscode.commands.registerCommand("cyanoplan.preview", startPreview),
    vscode.commands.registerCommand("cyanoplan.stopPreview", stopPreview),
    vscode.commands.registerCommand("cyanoplan.refresh", () => tree.refresh()),
    vscode.workspace.onDidChangeConfiguration((e) => {
      if (e.affectsConfiguration("cyanoplan.path")) {
        void client?.stop().then(() => startClient(context, tree, status));
      }
    }),
    { dispose: stopPreview },
  );
  startClient(context, tree, status);
  return {
    design: currentDesign,
    ready: async () => {
      for (let i = 0; i < 100 && !(await currentDesign()); i++) {
        await new Promise((r) => setTimeout(r, 100));
      }
    },
  };
}

export function deactivate(): Thenable<void> | undefined {
  stopPreview();
  return client?.stop();
}
