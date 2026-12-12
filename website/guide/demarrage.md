# Démarrage

## Installer

Cyanoplan est un binaire unique, sans dépendance, qui fonctionne hors ligne. Choisis la méthode qui te convient :

::: code-group

```bash [npm]
npm install --save-dev cyanoplan   # ou, sans installer : npx cyanoplan …
```

```bash [Cargo]
cargo install cyanoplan
```

```bash [Binaire]
# Linux, macOS et Windows : télécharge l'archive de ta plateforme sur
# https://github.com/orodrigue12/cyanoplan/releases et place le binaire dans ton PATH.
```

```bash [Sources]
git clone https://github.com/orodrigue12/cyanoplan && cd cyanoplan
cargo install --path .   # Rust 1.86 ou plus récent
```

:::

Deux commandes sont installées : `cyanoplan` et son raccourci `cyano`. Les exemples de cette documentation utilisent `cyano`.

## Créer un projet

```bash
cyano init mon-projet --name "Mon Projet" --profile web
```

Sans `--name` ni `--profile`, `init` pose les questions dans le terminal. Avec `--yes`, ou hors d'un terminal (CI, script), il prend les valeurs par défaut. Dans un projet existant, `cyano init .` ajoute la structure sans toucher aux fichiers déjà présents.

Le projet contient :

```text
mon-projet/
├── CLAUDE.md · AGENTS.md · .cursor/rules/ · .claude/commands/ · .claude/skills/cyanoplan/
├── .mcp.json · .cursor/mcp.json     ← serveurs MCP cyanoplan et LikeC4
├── .vscode/extensions.json
├── cyanoplan.json                  ← configuration et état de la conception
└── docs/
    ├── 00-vision/                  vision.md · personas.md · glossaire.md
    ├── 01-domaine/                 context-map.cml · evenements.md
    ├── 02-regles-metier/           regles.md · features/*.feature · decisions/*.dmn · processus/*.bpmn
    ├── 03-uml/                     cas-utilisation.puml · classes.puml · sequences/ · etats/ · activites/
    ├── 04-architecture/            model.c4 · adr/
    ├── 05-donnees/                 schema.dbml · schemas/
    ├── 06-api/                     openapi.yaml · asyncapi.yaml
    ├── 07-ux-ui/                   parcours.md · flows.md · wireframes/ · tokens.json
    └── 99-tracabilite/             matrice.md
```

Les fichiers contiennent un **exemple fil rouge** (gestion de commandes) qui montre le niveau de détail attendu. Remplace-le par ton domaine, couche par couche.

## La boucle de travail

```bash
cyano check      # qu'est-ce qui manque ou se contredit ?
cyano add rg "Une commande refusée a un motif"   # ajoute RG-008 au bon endroit
cyano trace      # régénère la matrice de traçabilité
cyano status     # avancement par couche et couverture
cyano validate 02   # valide la couche des règles métier si elle est prête
cyano serve      # le site de la conception, rechargé à chaque modification
cyano guard      # peut-on coder ? (aussi en hook git et en CI)
```

Chaque commande a son aide : `cyano check --help`. La liste complète est dans la [référence des commandes](/reference/commandes).

## Ensuite

- Comprendre [la méthode](./methode) et l'ordre des couches.
- Laisser [un agent IA](./agents) rédiger les couches avec toi.
- Installer [l'extension VS Code / Cursor](./editeur).
- Parcourir [l'exemple complet](/exemple).
