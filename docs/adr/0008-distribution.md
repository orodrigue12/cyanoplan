# ADR-0008 — Distribution : binaires, crates.io et paquet npm

- **Statut :** accepté (mise en œuvre en Phase 7)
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
