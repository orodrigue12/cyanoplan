# ADR-0007 — Tests et qualité : `cargo test`, `tempfile`, rustfmt, clippy

- **Statut :** accepté
- **Date :** 2026-12-08

## Contexte et problème

Le passage à Rust ne doit provoquer aucune régression de `init` et `check`.

## Décision

- Tests unitaires dans chaque module (`cargo test`), avec un cas positif et un cas négatif par vérification. Les projets de test sont créés dans des dossiers temporaires avec **`tempfile`** (dépendance de développement uniquement).
- Tests d'intégration (`tests/cli.rs`) qui lancent le binaire et comparent sa sortie aux sorties de la v0.1.0 enregistrées dans `tests/golden/`. Pas d'`assert_cmd` ni d'`insta` : `std::process::Command` et de simples fichiers de référence suffisent.
- **rustfmt** (`rustfmt.toml`) et **clippy** (`-D warnings`) remplacent Prettier et ESLint ; `.editorconfig` pour les autres fichiers.
- CI GitHub Actions : format, clippy, tests et build sur Linux, macOS et Windows, avec Rust stable et la version minimale déclarée dans `Cargo.toml` (`rust-version`).

## Conséquences

- ✅ Une seule dépendance de développement.
- ⚠️ Les fichiers de `tests/golden/` ne doivent changer que si le comportement change volontairement.
