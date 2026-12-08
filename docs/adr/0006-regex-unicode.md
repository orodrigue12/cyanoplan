# ADR-0006 — `regex` et `unicode-normalization` pour l'analyse du texte

- **Statut :** accepté
- **Date :** 2026-12-08

## Contexte et problème

Les vérifications repèrent des identifiants (`RG-001`, `@RG-001`, `## UC-001`) dans des fichiers texte, et `init` transforme le nom du projet en identifiant (`Épicerie Démo` → `epicerie_demo`).

## Décision

- **`regex`** : moteur sans retour arrière (temps linéaire garanti), maintenu par l'équipe Rust. Les expressions utilisent des frontières de mot ASCII (`(?-u:\b)`) et des chiffres `[0-9]` pour reproduire exactement les expressions JavaScript de la v0.1.0.
- **`unicode-normalization`** : décomposition NFD pour retirer les accents, comme `String.prototype.normalize('NFD')`.

## Conséquences

- ✅ Mêmes résultats que la v0.1.0 (vérifié par les tests d'intégration).
- 🔁 Phase 2 : des analyseurs dédiés par format (YAML, JSON, XML avec ADR-0009) remplacent une partie des expressions régulières.
