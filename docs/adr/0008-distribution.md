# ADR-0008 — Distribution : binaires, crates.io et paquet npm

- **Statut :** accepté, mis en œuvre en v1.0.0
- **Date :** 2026-12-08

## Contexte et problème

La documentation promet `npx cyanoplan init`. Le binaire est désormais écrit en Rust.

## Options envisagées

1. crates.io seulement (`cargo install cyanoplan`).
2. Binaires précompilés sur GitHub Releases.
3. Paquet npm qui fournit le binaire de la plateforme (modèle de Biome ou esbuild : un paquet par plateforme en dépendance optionnelle).

## Décision

Les trois : binaires précompilés sur GitHub Releases, publication sur crates.io, et un paquet npm `cyanoplan` qui installe le bon binaire, pour garder `npx cyanoplan`.

## Conséquences

- ✅ `npx cyanoplan@latest init` continue de fonctionner pour les équipes JavaScript.
- ✅ Installation possible sans Node.
- ⚠️ Pipeline de publication plus riche (Phase 7).

## Mise en œuvre (v1.0.0)

Le workflow `.github/workflows/release.yml` part d'un tag `vX.Y.Z` :

- binaires pour six plateformes : Linux x64 et arm64 (musl, donc statiques et valables aussi sur Alpine), macOS Intel et Apple Silicon, Windows x64 et arm64 ; archives et `SHA256SUMS` dans la version GitHub ;
- `cargo publish` sur crates.io ;
- npm : un paquet `@cyanoplan/cli-<os>-<cpu>` par plateforme (champs `os` et `cpu`) et le lanceur `cyanoplan`, qui les déclare en dépendances optionnelles et lance le binaire installé. Le lanceur n'a aucune dépendance et ne télécharge rien à l'installation (pas de script `postinstall`) ;
- l'extension VS Code / Cursor, une par plateforme avec le binaire inclus (voir ADR-0014), sur le Marketplace et sur Open VSX.

La GitHub Action télécharge le binaire publié de sa version, vérifie sa somme de contrôle, et ne compile depuis les sources que s'il n'existe pas.

