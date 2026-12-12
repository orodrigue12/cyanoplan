// End-to-end test, run inside the editor (VS Code or Cursor) on a fresh
// project: language features through the editor's own APIs, the side view's
// data and two commands. Started by scripts/test.mjs.

import * as assert from "node:assert/strict";
import * as vscode from "vscode";
import type { Api } from "../src/extension";

async function until<T>(what: string, probe: () => Promise<T | undefined | false> | T | undefined | false): Promise<T> {
  const end = Date.now() + 20000;
  for (;;) {
    const value = await probe();
    if (value) {
      return value;
    }
    if (Date.now() > end) {
      throw new Error(`délai dépassé : ${what}`);
    }
    await new Promise((r) => setTimeout(r, 100));
  }
}

function text(hovers: vscode.Hover[]): string {
  return hovers
    .flatMap((h) => h.contents)
    .map((c) => (typeof c === "string" ? c : "value" in c ? c.value : ""))
    .join("\n");
}

function positionOf(doc: vscode.TextDocument, needle: string): vscode.Position {
  const offset = doc.getText().indexOf(needle);
  assert.ok(offset >= 0, `${needle} absent de ${doc.uri.fsPath}`);
  return doc.positionAt(offset);
}

export async function run(): Promise<void> {
  const ext = vscode.extensions.getExtension<Api>("cyanoplan.cyanoplan");
  assert.ok(ext, "extension absente");
  const api = await ext.activate();
  await api.ready();
  const root = vscode.workspace.workspaceFolders?.[0]?.uri;
  assert.ok(root);
  const file = (rel: string) => vscode.Uri.joinPath(root, ...rel.split("/"));

  // Side view data.
  const design = await api.design();
  const rules = design?.layers.find((l) => l.layer === "02-regles-metier");
  assert.ok(rules?.elements.some((e) => e.id === "RG-001"), "RG-001 dans la vue");

  // Hover, definition, references on RG-003 in a Gherkin file.
  const feature = await vscode.workspace.openTextDocument(file("docs/02-regles-metier/features/commande.feature"));
  const at = positionOf(feature, "RG-003").translate(0, 2);
  const hover = await until("survol", async () => {
    const h = await vscode.commands.executeCommand<vscode.Hover[]>("vscode.executeHoverProvider", feature.uri, at);
    return text(h).includes("RG-003") ? text(h) : undefined;
  });
  assert.match(hover, /Règle de gestion/);
  const defs = await vscode.commands.executeCommand<(vscode.Location | vscode.LocationLink)[]>(
    "vscode.executeDefinitionProvider",
    feature.uri,
    at,
  );
  const target = defs.map((d) => ("targetUri" in d ? d.targetUri : d.uri))[0];
  assert.ok(target?.path.endsWith("docs/02-regles-metier/regles.md"), `définition : ${target?.path}`);
  const refs = await vscode.commands.executeCommand<vscode.Location[]>("vscode.executeReferenceProvider", feature.uri, at);
  assert.ok(refs.length > 2, `citations : ${refs.length}`);

  // Unsaved edit: a duplicate identifier shows up in Problems, and goes away.
  const regles = await vscode.workspace.openTextDocument(file("docs/02-regles-metier/regles.md"));
  await vscode.window.showTextDocument(regles);
  const end = regles.lineAt(regles.lineCount - 1).range.end;
  const edit = new vscode.WorkspaceEdit();
  edit.insert(regles.uri, end, "\n| RG-001 | Doublon | — |\n\nVoir RG-00");
  assert.ok(await vscode.workspace.applyEdit(edit));
  await until("problème duplicate-id", () =>
    vscode.languages.getDiagnostics(regles.uri).find((d) => String(d.code) === "duplicate-id"),
  );

  // Completion of identifiers after « RG-00 ».
  const last = regles.lineAt(regles.lineCount - 1).range.end;
  const list = await vscode.commands.executeCommand<vscode.CompletionList>(
    "vscode.executeCompletionItemProvider",
    regles.uri,
    last,
  );
  const labels = list.items.map((i) => (typeof i.label === "string" ? i.label : i.label.label));
  assert.ok(labels.includes("RG-001"), `complétion : ${labels.slice(0, 5).join(", ")}`);

  await vscode.commands.executeCommand("workbench.action.files.revert");
  await until(
    "problème effacé",
    () => !vscode.languages.getDiagnostics(regles.uri).some((d) => String(d.code) === "duplicate-id"),
  );

  // Commands of the command line.
  assert.equal(await vscode.commands.executeCommand<number>("cyanoplan.trace"), 0);
  assert.equal(await vscode.commands.executeCommand<number>("cyanoplan.add", "rg", "Règle ajoutée par le test"), 0);
  await until("nouvelle règle dans la vue", async () =>
    (await api.design())?.layers.flatMap((l) => l.elements).find((e) => e.title === "Règle ajoutée par le test"),
  );
  if (process.env.CYANOPLAN_TEST_SABOTAGE) {
    assert.fail("échec volontaire (CYANOPLAN_TEST_SABOTAGE)");
  }
  console.log("[suite cyanoplan] survol, définition, citations, problèmes, complétion, vue et commandes : OK");
}
