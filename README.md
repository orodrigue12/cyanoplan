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
# Depuis le dépôt cloné (Rust 1.86 ou plus récent)
cargo run -- init ../mon-projet --name "Mon Projet" --profile web

# Ou installé depuis les sources
cargo install --path .
cyanoplan init mon-projet --name "Mon Projet"

# (après publication) via npm, crates.io ou les binaires de GitHub Releases
npx cyanoplan init mon-projet --name "Mon Projet"
```

Sans `--name` ni `--profile`, `init` pose les questions dans le terminal (nom, profil, confirmation). Avec `--yes`, ou hors d'un terminal (CI, script), il prend les valeurs par défaut sans rien demander.

### Profils

| Profil | Pour | Ce qui change par rapport au modèle complet |
|---|---|---|
| `web` (défaut) | Application web | Rien : le modèle complet, de la vision à l'UX/UI |
| `mobile` | Application mobile | Exigences hors ligne et notifications, règle RG-008, wireframe du suivi, ADR sur la plateforme |
| `api` | API / back-end | Pas de couche 07-ux-ui ni d'écrans, sécurité dans `openapi.yaml`, ADR sur le versionnage et l'authentification |
| `saas` | SaaS multi-locataire | Isolation des locataires et abonnement (RG-008, RG-009), ADR sur l'isolation des données |
| `entreprise` | Système d'entreprise | Habilitations par rôle et journal d'audit (RG-008, RG-009), ADR sur les habilitations |

Chaque profil part du même exemple fil rouge (gestion de commandes) et passe `cyanoplan check` sans avertissement. Les profils sont décrits dans `profiles/` : un manifeste `profile.json` (fichiers retirés, petites modifications) et des fichiers ajoutés.

Ensuite, dans le projet :

```bash
cyanoplan check                    # vérifie la complétude et la traçabilité de la conception
cyanoplan trace                    # régénère la matrice de traçabilité
cyanoplan trace --check            # échoue si la matrice n'est pas à jour (utile en CI)
cyanoplan graph > graphe.mmd       # graphe de traçabilité en Mermaid
cyanoplan graph --format json      # le même graphe en JSON
cyanoplan check --format sarif     # rapport SARIF 2.1.0 (GitHub code scanning)
cyanoplan add rg "Titre"           # ajoute RG-008 (identifiant libre suivant) dans regles.md
cyanoplan add uc "Titre" --dry-run # montre ce qui serait ajouté, sans écrire
cyanoplan status                   # avancement par couche et couverture
cyanoplan validate 02              # passe 02-regles-metier à « validated » si elle est prête
cyanoplan export                   # site statique de la conception dans site/
cyanoplan export --pdf             # en plus, la conception complète en PDF
cyanoplan serve                    # aperçu sur http://127.0.0.1:4000, rechargé à chaque modification
```

### Ajouter un élément

`cyanoplan add <type> "Titre"` écrit l'élément dans sa source de vérité avec l'identifiant libre suivant. Un identifiant déjà cité quelque part, même supprimé, n'est jamais réutilisé.

| Type | Fichier |
|---|---|
| `obj`, `exi`, `enf` | `docs/00-vision/vision.md` |
| `per` | `docs/00-vision/personas.md` |
| `evt` | `docs/01-domaine/evenements.md` |
| `rg` | `docs/02-regles-metier/regles.md` |
| `uc` | `docs/03-uml/cas-utilisation.md` (fiche) et `cas-utilisation.puml` |
| `ent` | `docs/03-uml/classes.puml` |
| `ecr` | `docs/07-ux-ui/parcours.md` |
| `adr` | nouveau fichier dans `docs/04-architecture/adr/`, à partir de `0000-modele.md` |

Seuls l'identifiant et le titre sont remplis ; le reste vaut `—` ou `à compléter`, pour que `check` continue de signaler ce qui manque.

### Valider une couche

`cyanoplan validate <couche>` (`02`, `regles` ou `02-regles-metier`) suit l'ordre de conception :

- une couche avec des erreurs n'est jamais validée ;
- une couche avec des avertissements ne l'est qu'avec `--force` ;
- les couches précédentes doivent déjà être validées (`--force` pour passer outre) ;
- `--to review` ou `--to draft` change le statut sans condition.

Seule la valeur de la couche change dans `cyanoplan.json` : le reste du fichier est conservé tel quel.

### Le site de la conception

`cyanoplan export` produit dans `site/` (ou `--output dossier`) un site statique qui s'ouvre hors ligne, même par un double-clic sur `index.html` :

- l'accueil montre l'avancement de chaque couche et la couverture ;
- chaque fichier de `docs/` a sa page : Markdown rendu, scénarios Gherkin colorés, tables de décision DMN, étapes BPMN, opérations OpenAPI, canaux AsyncAPI, nuancier des design tokens ;
- chaque identifiant est un lien vers la page de son élément, qui montre où il est défini, ce qu'il relie, ce qui le cite et son voisinage en diagramme ;
- la recherche (touche `/`) trouve un élément par identifiant ou par titre.

Les diagrammes Mermaid sont dessinés sans réseau : Mermaid est intégré au binaire. Les diagrammes PlantUML sont dessinés si `plantuml` est installé (`plantuml` dans le PATH, `CYANOPLAN_PLANTUML` ou `PLANTUML_JAR` avec Java) ; sinon leur source est affichée. Pour utiliser un serveur PlantUML, choisis-le explicitement : `--plantuml-server https://www.plantuml.com/plantuml` (le texte des diagrammes lui est alors envoyé).

`cyanoplan export --pdf` écrit aussi `site/conception.html`, toute la conception sur une page imprimable, et la convertit en `site/conception.pdf` avec Chrome, Chromium ou Edge s'il est installé (`CYANOPLAN_BROWSER=/chemin/du/navigateur` pour en choisir un). Sans navigateur, ouvre `conception.html` et imprime-la en PDF.

`cyanoplan serve` sert le même site sur `http://127.0.0.1:4000` (`--port`, `--open`) et recharge la page à chaque modification de `docs/`. Ajoute `site/` à ton `.gitignore` si tu ne veux pas versionner le site.

### Ce que vérifie `check`

`check` lit tous les fichiers de `docs/` (Markdown, Gherkin, PlantUML, CML, DBML, DMN, BPMN, OpenAPI, AsyncAPI, JSON Schema), en tire un **graphe de traçabilité** (chaque élément est défini dans un seul fichier, sa source de vérité) puis applique ces vérifications :

| Vérification | Niveau par défaut | Ce qui est signalé |
|---|---|---|
| `required-files` | erreur | Fichier de conception manquant |
| `template-vars` | erreur | Variable `{{…}}` non remplacée |
| `duplicate-id` | erreur | Identifiant défini deux fois |
| `unknown-reference` | erreur | Identifiant cité mais défini nulle part |
| `rule-without-spec` | avertissement | Règle sans scénario Gherkin ni table DMN |
| `usecase-without-sheet` | avertissement | Cas d'utilisation sans fiche |
| `usecase-without-behavior` | avertissement | Cas d'utilisation sans diagramme de séquence ni d'activité |
| `usecase-without-screen` | avertissement | Cas d'utilisation sans écran (sauf « — » dans la fiche) |
| `event-not-modeled` | avertissement | Événement absent du modèle de domaine ou d'AsyncAPI |
| `status-mismatch` | avertissement | Statuts différents entre CML, PlantUML, DBML, OpenAPI, AsyncAPI et JSON Schema |
| `forbidden-term` | avertissement | Synonyme interdit du glossaire employé |
| `enf-without-adr` | avertissement | Exigence non fonctionnelle citée par aucun ADR |
| `not-in-matrix` | avertissement | Règle ou cas d'utilisation absent de la matrice |
| `matrix-outdated` | avertissement | Matrice différente de ce que produirait `cyanoplan trace` |
| `screen-without-wireframe` | info | Écran sans wireframe |
| `open-questions` | info | Questions ouvertes |
| `layer-status` | info | Couches non validées |

Chaque niveau se règle dans `cyanoplan.json` (`error`, `warning`, `info` ou `off`) :

```json
{
  "checks": {
    "forbidden-term": "error",
    "screen-without-wireframe": "off"
  }
}
```

`check` sort avec le code 1 dès qu'il reste une erreur. Pour afficher les résultats dans GitHub, envoie le rapport SARIF à `github/codeql-action/upload-sarif`.

### La matrice de traçabilité

`cyanoplan trace` reconstruit le tableau de `docs/99-tracabilite/matrice.md` à partir des fiches de cas d'utilisation (lignes Exigences, Règles, Entités, Écrans), des scénarios Gherkin et des opérations OpenAPI. Seul le bloc entre `<!-- cyanoplan:matrice:début -->` et `<!-- cyanoplan:matrice:fin -->` est réécrit : tes notes autour sont conservées.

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
- [x] Moteur de traçabilité : `check` sur un graphe, sorties JSON et SARIF, `cyanoplan graph`, `cyanoplan trace` (v0.3.0)
- [x] Profils de projet (web, mobile, API, SaaS, entreprise), `init` interactif, `add`, `status`, `validate` (v0.4.0)
- [x] `cyanoplan export` (site statique hors ligne, PDF) et `cyanoplan serve` (v0.5.0)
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
