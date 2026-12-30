# Contribuer à Cyanoplan

Merci de ton intérêt ! Les contributions sont bienvenues : nouveaux templates, profils de projet, vérifications, traductions, corrections.

## Avant de commencer

- Pour un changement important, ouvre d'abord une issue pour en discuter.
- Respecte les principes du projet : tout est texte, traçabilité par identifiants (`OBJ`, `PER`, `EXI`, `ENF`, `RG`, `UC`, `ENT`, `EVT`, `ECR`, `ADR`), contenu généré en français et code en anglais, fonctionnement hors ligne, dépendances minimales.
- Toute nouvelle dépendance doit être justifiée par un ADR dans [`docs/adr/`](docs/adr/README.md).

## Mettre en place l'environnement

Il faut Rust 1.86 ou plus récent ([rustup](https://rustup.rs)).

```bash
cargo build
cargo run -- init /tmp/demo --name "Démo"
cargo run -- check /tmp/demo
```

## Avant d'ouvrir une pull request

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

- Chaque vérification de `src/checks/` a ses tests unitaires (un cas positif, un cas négatif au minimum).
- `tests/cli.rs` compare la sortie du binaire à `tests/golden/`. Ne modifie ces fichiers que si tu changes volontairement le comportement, et explique pourquoi dans la PR.
- Le texte affiché passe par `src/i18n/` : pas de chaîne affichée codée en dur dans les commandes.
- Modifier `template/` change ce que reçoivent tous les utilisateurs : respecte la syntaxe officielle de chaque langage (PlantUML, LikeC4, Context Mapper, Gherkin, DMN 1.3, BPMN 2.0, DBML, OpenAPI 3.1, AsyncAPI 3.0).
- `UPDATE_GOLDEN=1 cargo test --test cli` régénère aussi la référence des commandes et des vérifications du site (`website/reference/`) ; une aide modifiée sans sa documentation fait échouer les tests.
- `examples/epicerie` doit rester complet : toutes les couches validées, sans erreur ni avertissement (un test le vérifie).
- Ajoute une ligne dans la section « Non publié » de [`CHANGELOG.md`](CHANGELOG.md).

## Organisation du code

| Dossier | Rôle |
|---|---|
| `src/cli/` | Commandes et affichage |
| `src/core/` | Chargement du projet, identifiants, utilitaires |
| `src/checks/` | Une vérification par fichier |
| `src/templates/` | Template intégré et initialisation |
| `src/i18n/` | Textes affichés (français, anglais à venir) |
| `src/mcp/`, `src/lsp/` | Serveurs MCP et de langage |
| `template/`, `profiles/` | Fichiers copiés dans les projets, et variantes par profil |
| `editors/vscode/` | Extension VS Code / Cursor (TypeScript) |
| `npm/` | Paquet npm : lanceur et paquets par plateforme |
| `website/` | Site de documentation (VitePress) |
| `examples/epicerie/` | Exemple complet, publié comme démo |

## Le site de documentation

```bash
cd website && npm install && npm run dev
```

## Publier une version

1. Mettre la même version dans `Cargo.toml` (puis `cargo build` pour `Cargo.lock`) et `editors/vscode/package.json`, et une section `## [X.Y.Z]` dans le CHANGELOG.
2. Pousser un tag `vX.Y.Z`. Le workflow « Publication » construit les binaires, crée la version GitHub, puis publie sur crates.io, npm, le Marketplace et Open VSX.

Les jobs de publication utilisent l'environnement GitHub `release`, qui porte les secrets `CARGO_REGISTRY_TOKEN`, `NPM_TOKEN` et `OVSX_PAT`. Le Marketplace n'a pas de jeton : il passe par le Trusted Publishing de l'éditeur `cyanoplan` (dépôt `orodrigue12/cyanoplan`, workflow `release.yml`, environnement `release`).

## Code de conduite

En participant, tu acceptes de respecter le [code de conduite](CODE_OF_CONDUCT.md).
