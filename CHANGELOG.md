# Changelog

Toutes les évolutions notables de Cyanoplan sont consignées ici.

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et le projet respecte le [versionnage sémantique](https://semver.org/lang/fr/).

## [Non publié]

## [0.4.0] — 2026-12-08

### Ajouté

- **Profils de projet** : `init --profile web|mobile|api|saas|entreprise`. `web` reste le modèle complet et le profil par défaut. Chaque profil passe `check` sans avertissement et a une matrice à jour dès sa création. Le profil est enregistré dans `cyanoplan.json` (`"profile"`).
- **`init` interactif** : sans `--name` ni `--profile`, dans un terminal, `init` demande le nom, le profil puis une confirmation. `--yes`, ou une entrée qui n'est pas un terminal, prend les valeurs par défaut (ADR-0010).
- **`cyanoplan add <type> "Titre"`** : ajoute un objectif, une persona, une exigence, une règle, un cas d'utilisation, une entité, un événement, un écran ou un ADR dans sa source de vérité, avec l'identifiant libre suivant. `--dry-run` montre l'ajout sans écrire.
- **`cyanoplan status`** : statut, nombre d'éléments, erreurs et avertissements de chaque couche, couverture (règles spécifiées, cas d'utilisation avec comportement et écran, écrans avec wireframe, exigences non fonctionnelles avec ADR), prochaine couche à valider. `--format json` disponible.
- **`cyanoplan validate <couche>`** : valide une couche sans erreur ni avertissement dont les couches précédentes sont validées ; `--force` accepte les avertissements et l'ordre, jamais les erreurs. `--to review|draft` change le statut sans condition.
- `init` génère la matrice de traçabilité à partir des fichiers du profil.
- ADR-0010 : `dialoguer` pour les questions interactives.

### Modifié

- Dans un projet créé avec un profil, les fichiers d'une couche absente de `layers` ne sont plus exigés (par exemple `07-ux-ui` pour une API), et les cas d'utilisation n'ont pas besoin d'écran sans couche 07-ux-ui. Les projets plus anciens, sans `"profile"`, gardent toutes les exigences.
- `AGENTS.md` du template présente `add`, `status` et `validate`, et interdit aux agents de valider avec `--force` sans l'accord de l'humain.

## [0.3.0] — 2026-12-08

### Ajouté

- **Moteur de traçabilité** : `check` construit un graphe à partir de tous les fichiers de `docs/`, avec un lecteur par format (Markdown, Gherkin, PlantUML, CML, DBML, DMN, BPMN, OpenAPI, AsyncAPI, JSON Schema). Chaque type d'élément a une seule source de vérité ; les plages `RG-001 à RG-006` sont développées.
- 18 vérifications, chacune avec un identifiant et un niveau réglable dans `cyanoplan.json` (`"checks": { "forbidden-term": "error" }`). Nouvelles : `duplicate-id`, `unknown-reference`, `usecase-without-behavior`, `usecase-without-screen`, `status-mismatch`, `forbidden-term`, `enf-without-adr`, `matrix-outdated`, `config`.
- `check --format json` et `check --format sarif` (SARIF 2.1.0, pour GitHub code scanning).
- `cyanoplan trace` régénère la matrice de traçabilité entre deux marqueurs, sans toucher aux notes autour ; `trace --check` échoue si elle n'est pas à jour.
- `cyanoplan graph` exporte le graphe en Mermaid (par défaut) ou en JSON, sur la sortie standard ou dans un fichier (`--output`).
- Template : fiches complètes pour les 4 cas d'utilisation, séquences `suivre-commande` et `expirer-commandes`, ADR-0002 à ADR-0004 qui couvrent les exigences non fonctionnelles, événements EVT-004 et EVT-005 dans la carte de contexte, matrice générée par `trace`, `cyanoplanVersion` dans `cyanoplan.json`.
- ADR-0009 : `quick-xml` pour lire DMN et BPMN.

### Modifié

- Les messages existants de `check` sont conservés. Les vérifications plus précises en ajoutent d'autres : un projet qui passait en v0.2.0 peut donc recevoir de nouveaux avertissements.
- Version minimale de Rust : 1.86 (au lieu de 1.85), exigée par `quick-xml`.
- Une ligne de tableau ajoutée sans en-tête (par exemple à la fin de `regles.md`) définit quand même son élément.
- Template : le synonyme interdit « état » devient « état de commande » dans le glossaire, et la description d'`asyncapi.yaml` est mise entre guillemets (elle n'était pas du YAML valide).
- Les agents (`AGENTS.md`, `.cursor/rules/`, `/cyano-review`, `/cyano-rules`) régénèrent la matrice avec `cyanoplan trace` au lieu de l'éditer à la main.

## [0.2.0] — 2026-12-08

### Modifié

- La CLI est réécrite en **Rust** : un binaire unique `cyanoplan`, sans dépendance à l'exécution, avec le template intégré (ADR-0001, ADR-0005).
- `init` et `check` donnent la même sortie qu'en v0.1.0 (vérifié par les tests d'intégration de `tests/golden/`). Seuls changent la version affichée et le texte de l'erreur quand `cyanoplan.json` n'est pas du JSON valide.
- Les couleurs respectent `NO_COLOR` et `CLICOLOR_FORCE`, et disparaissent hors terminal (ADR-0003).
- Les fichiers de `docs/` sont parcourus dans l'ordre alphabétique sur toutes les plateformes : l'ordre des messages de `check` ne dépend plus du système de fichiers.
- `check` ne plante plus quand `docs/07-ux-ui/` est absent.
- Les arguments inconnus ou mal formés (par exemple `check --nope`) sont signalés en français au lieu d'être ignorés silencieusement (ADR-0002).

### Ajouté

- Code organisé en `src/cli/`, `src/core/`, `src/checks/` (une vérification par fichier), `src/templates/` et `src/i18n/` (textes en français, anglais prévu).
- Tests unitaires pour chaque vérification et tests d'intégration `init` puis `check`.
- rustfmt, clippy, `.editorconfig`, `.gitattributes` et une CI GitHub Actions (Linux, macOS, Windows ; Rust stable et 1.85).
- ADR du dépôt dans `docs/adr/`, une par dépendance (ADR-0001 à ADR-0008).
- Fichiers communautaires : `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, modèles d'issues et de pull request.

### Supprimé

- La CLI JavaScript `bin/cyanoplan.js` et `package.json`. Le paquet npm reviendra en Phase 7 pour distribuer le binaire (ADR-0008).

## [0.1.0]

### Ajouté

- Templates des 8 couches de conception, de la vision à l'UX/UI, avec l'exemple fil rouge de gestion de commandes.
- Instructions pour les agents : `AGENTS.md`, `CLAUDE.md`, `.cursor/rules/`, commandes `/cyano-*`.
- CLI Node.js `init` et `check`.

[Non publié]: https://github.com/orodrigue12/cyanoplan/compare/v0.4.0...HEAD
[0.4.0]: https://github.com/orodrigue12/cyanoplan/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/orodrigue12/cyanoplan/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/orodrigue12/cyanoplan/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/orodrigue12/cyanoplan/releases/tag/v0.1.0
