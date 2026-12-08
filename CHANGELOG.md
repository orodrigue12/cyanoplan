# Changelog

Toutes les évolutions notables de Cyanoplan sont consignées ici.

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et le projet respecte le [versionnage sémantique](https://semver.org/lang/fr/).

## [Non publié]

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

[Non publié]: https://github.com/orodrigue12/cyanoplan/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/orodrigue12/cyanoplan/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/orodrigue12/cyanoplan/releases/tag/v0.1.0
