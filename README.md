# Cyanoplan

> **The Software Design Blueprint Framework** — concevoir toute l'application *avant* la première ligne de code.

Au XIXᵉ siècle, les architectes et les ingénieurs reproduisaient leurs plans par **cyanotype** : des tirages bleus, les fameux *blueprints*. Aucun bâtiment ne se construisait sans eux.

**Cyanoplan** applique ce principe au logiciel, à l'ère des agents IA. Il initialise dans ton projet une structure complète de conception, entièrement **« as code »** (fichiers texte versionnés), que **Claude Code**, **Cursor** et **VS Code** savent lire, générer et faire évoluer :

| Couche | Ce qu'on modélise | Format |
|---|---|---|
| 00 · Vision | Problème, objectifs, périmètre, personas, glossaire | Markdown |
| 01 · Domaine | Bounded contexts, agrégats, événements métier | Context Mapper (`.cml`), Markdown |
| 02 · Règles métier | Règles de gestion, décisions, processus | Gherkin (`.feature`), DMN, BPMN |
| 03 · UML | Cas d'utilisation, classes, séquences, états, activités | PlantUML (`.puml`) |
| 04 · Architecture | Modèle C4, décisions d'architecture | LikeC4 (`.c4`), ADR |
| 05 · Données | Modèle de données, schémas | DBML, JSON Schema |
| 06 · API | Contrats synchrones et asynchrones | OpenAPI 3.1, AsyncAPI 3 |
| 07 · UX/UI | Parcours, flows, wireframes, design tokens | Mermaid, PlantUML Salt, DTCG JSON |

Tout est **traçable** : chaque élément porte un identifiant (`RG-001`, `UC-001`, `ENT-001`…) et les fichiers se référencent entre eux. Une matrice de traçabilité relie les besoins aux règles, aux modèles et aux tests.

---

## Démarrage rapide

Cyanoplan est un binaire unique, écrit en Rust, qui fonctionne hors ligne : le template est intégré au binaire.

```bash
# Depuis le dépôt cloné (Rust 1.85 ou plus récent)
cargo run -- init ../mon-projet --name "Mon Projet"

# Ou installé depuis les sources
cargo install --path .
cyanoplan init mon-projet --name "Mon Projet"

# (après publication) via npm, crates.io ou les binaires de GitHub Releases
npx cyanoplan init mon-projet --name "Mon Projet"
```

Ensuite, dans le projet :

```bash
cyanoplan check     # vérifie la complétude et la traçabilité de la conception
```

Ouvre le projet dans VS Code ou Cursor : les extensions recommandées te sont proposées automatiquement (`.vscode/extensions.json`).

## Le workflow

```
Vision ─► Domaine ─► Règles métier ─► UML ─► Architecture ─► Données & API ─► UX/UI ─► Revue ─► Implémentation
```

Chaque étape a sa **commande Claude Code** (dans `.claude/commands/`) :

| Commande | Rôle |
|---|---|
| `/cyano-vision` | Rédige la vision, les personas et le glossaire à partir de ton idée |
| `/cyano-domain` | Découpe le domaine (DDD), agrégats, événements |
| `/cyano-rules` | Extrait et formalise les règles métier en Gherkin, DMN, BPMN |
| `/cyano-uml` | Produit les diagrammes UML cohérents avec le domaine et les règles |
| `/cyano-architecture` | Modèle C4 + ADR |
| `/cyano-data-api` | Schéma DBML, OpenAPI, AsyncAPI |
| `/cyano-ux` | Parcours, flows, wireframes, design tokens |
| `/cyano-review` | Audit de cohérence et de traçabilité avant implémentation |

Dans **Cursor**, les mêmes règles sont chargées via `.cursor/rules/cyanoplan.mdc` ; les autres agents lisent `AGENTS.md`.

## La règle d'or

> **Aucune ligne de code ne s'écrit sans une conception validée.**
> Toute règle métier implémentée doit exister dans `docs/02-regles-metier/`. Si elle n'y est pas, on l'y ajoute d'abord.

Les agents IA sont instruits pour respecter cette règle (voir `CLAUDE.md` / `AGENTS.md`).

## Extensions recommandées (VS Code / Cursor)

| Extension | Usage |
|---|---|
| PlantUML (`jebbs.plantuml`) | Aperçu des diagrammes UML et wireframes Salt |
| Markdown Preview Mermaid (`bierner.markdown-mermaid`) | Diagrammes Mermaid dans l'aperçu Markdown |
| LikeC4 (`likec4.likec4-vscode`) | Architecture C4 avec aperçu live |
| Context Mapper (`contextmapper.context-mapper-vscode-extension`) | Modélisation DDD |
| Cucumber (`CucumberOpen.cucumber-official`) | Coloration et validation Gherkin |
| BPMN/DMN Editor (`kie-group.vscode-extension-kie-editors`) | Processus et tables de décision |
| Draw.io Integration (`hediet.vscode-drawio`) | Schémas libres et flows |
| Excalidraw (`pomdtr.excalidraw-editor`) | Esquisses, event storming |
| DBML (`matt-meyers.vscode-dbml`) | Modèle de données |
| OpenAPI (`42Crunch.vscode-openapi`) | Contrats d'API |

Serveurs MCP utiles pour les agents : **LikeC4** (`@likec4/mcp`), **Figma** (`https://mcp.figma.com/mcp`) pour les maquettes haute fidélité.

## Structure générée

```
mon-projet/
├── CLAUDE.md · AGENTS.md · .cursor/rules/ · .claude/commands/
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

Les fichiers générés contiennent un **exemple fil rouge** (gestion de commandes) pour montrer le niveau de détail attendu. Remplace-le par ton domaine.

## Conventions d'identifiants

| Préfixe | Élément | Exemple |
|---|---|---|
| `OBJ` | Objectif métier | `OBJ-01` |
| `PER` | Persona | `PER-01` |
| `EXI` | Exigence fonctionnelle | `EXI-001` |
| `ENF` | Exigence non fonctionnelle | `ENF-001` |
| `RG` | Règle de gestion | `RG-001` |
| `UC` | Cas d'utilisation | `UC-001` |
| `ENT` | Entité / agrégat | `ENT-001` |
| `EVT` | Événement métier | `EVT-001` |
| `ECR` | Écran | `ECR-001` |
| `ADR` | Décision d'architecture | `ADR-0001` |

## Feuille de route

- [x] Templates des 8 couches de conception
- [x] Instructions agents (Claude Code, Cursor, AGENTS.md)
- [x] CLI `init` et `check`
- [x] CLI réécrite en Rust, testée sur Linux, macOS et Windows (v0.2.0)
- [ ] Moteur de traçabilité : `check` sur un graphe, sorties JSON et SARIF, `cyanoplan graph`
- [ ] `cyanoplan export` : site statique de la conception (diagrammes rendus)
- [ ] `cyanoplan trace` : génération automatique de la matrice de traçabilité
- [ ] Profils de projet (web, mobile, API, SaaS, entreprise), `init` interactif, `add`, `status`, `validate`
- [ ] Serveur MCP Cyanoplan, `cyanoplan guard`, GitHub Action
- [ ] Extension VS Code / Cursor
- [ ] Site de documentation et version 1.0

## Contribuer

Les contributions sont bienvenues : nouveaux templates, profils de projet, vérifications, traductions. Lis le [guide de contribution](CONTRIBUTING.md) et ouvre une issue pour en discuter.

```bash
cargo fmt --all && cargo clippy --all-targets -- -D warnings && cargo test
```

Les choix techniques du dépôt sont tracés dans [`docs/adr/`](docs/adr/README.md) ; l'historique des versions dans le [CHANGELOG](CHANGELOG.md).

## Licence

[MIT](LICENSE)
