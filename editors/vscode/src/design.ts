// Side view « Conception »: the layers of the design with their status, and
// their elements; a click opens the definition.

import * as vscode from "vscode";

export interface Location {
  uri: string;
  range: { start: { line: number; character: number } };
}

export interface Element {
  id: string;
  title: string;
  type: string;
  location: Location | null;
}

export interface Layer {
  layer: string;
  label: string;
  status: string | null;
  errors: number;
  warnings: number;
  elements: Element[];
}

/** Answer of the `cyanoplan/design` request of the language server. */
export interface Design {
  root: string;
  profile: string;
  layers: Layer[];
  nextToValidate: string | null;
}

type Node = { kind: "layer"; layer: Layer } | { kind: "element"; element: Element };

const STATUS_ICON: Record<string, string> = { validated: "pass-filled", review: "eye", draft: "edit" };
const STATUS_LABEL: Record<string, string> = { validated: "validée", review: "en revue", draft: "brouillon" };

export class DesignTree implements vscode.TreeDataProvider<Node> {
  private readonly changed = new vscode.EventEmitter<Node | undefined>();
  readonly onDidChangeTreeData = this.changed.event;

  constructor(private readonly load: () => Promise<Design | undefined>) {}

  refresh(): void {
    this.changed.fire(undefined);
  }

  async getChildren(node?: Node): Promise<Node[]> {
    if (!node) {
      const design = await this.load();
      return (design?.layers ?? []).map((layer) => ({ kind: "layer", layer }));
    }
    if (node.kind === "layer") {
      return node.layer.elements.map((element) => ({ kind: "element", element }));
    }
    return [];
  }

  getTreeItem(node: Node): vscode.TreeItem {
    if (node.kind === "layer") {
      const l = node.layer;
      const status = l.status ?? "draft";
      const item = new vscode.TreeItem(
        l.label,
        l.elements.length > 0 ? vscode.TreeItemCollapsibleState.Collapsed : vscode.TreeItemCollapsibleState.None,
      );
      const problems = [l.errors > 0 ? `${l.errors} ✖` : "", l.warnings > 0 ? `${l.warnings} ⚠` : ""]
        .filter(Boolean)
        .join(" ");
      item.description = [STATUS_LABEL[status] ?? status, problems].filter(Boolean).join(" · ");
      item.tooltip = `${l.layer} — ${STATUS_LABEL[status] ?? status}, ${l.elements.length} élément(s), ${l.errors} erreur(s), ${l.warnings} avertissement(s)`;
      item.iconPath = new vscode.ThemeIcon(
        l.errors > 0 ? "error" : STATUS_ICON[status] ?? "circle-outline",
        l.errors > 0 ? new vscode.ThemeColor("errorForeground") : undefined,
      );
      item.contextValue = "layer";
      return item;
    }
    const e = node.element;
    const item = new vscode.TreeItem(e.id, vscode.TreeItemCollapsibleState.None);
    item.description = e.title;
    item.tooltip = `${e.id} · ${e.type}\n${e.title}`;
    item.iconPath = new vscode.ThemeIcon("symbol-constant");
    item.contextValue = "element";
    if (e.location) {
      const line = e.location.range.start.line;
      item.command = {
        command: "vscode.open",
        title: "Ouvrir la définition",
        arguments: [vscode.Uri.parse(e.location.uri), { selection: new vscode.Range(line, 0, line, 0) }],
      };
    }
    return item;
  }
}
