# ADR-0011 — Rendu HTML du Markdown avec `pulldown-cmark`

- **Statut :** accepté
- **Date :** 2026-12-08

## Contexte et problème

`cyanoplan export` (v0.5.0) transforme les fichiers Markdown de `docs/` en pages HTML. Ces fichiers utilisent des tableaux, des listes, des blocs de code (dont des blocs `mermaid`) et des liens. Le site doit aussi relier chaque identifiant (`RG-001`, `UC-002`…) à la page de son élément, ce qui demande de savoir à quelle ligne du fichier source correspond chaque morceau de texte.

## Options envisagées

1. **Convertisseur écrit à la main** : aucune dépendance, mais CommonMark et les tableaux GFM ont beaucoup de cas limites ; le rendu serait faux sur des fichiers écrits par des humains et des agents.
2. **`pulldown-cmark`** : analyseur CommonMark de référence en Rust (utilisé par `rustdoc` et `mdBook`), avec les tableaux GFM ; il donne la position de chaque événement dans le texte source. Sans ses options par défaut, il n'ajoute que `bitflags`, `memchr` et `unicase`.
3. **`comrak`** : très complet (GFM entier), mais plus lourd et construit un arbre en mémoire dont on n'a pas besoin.

## Décision

Option 2 : **`pulldown-cmark`** 0.13 avec `default-features = false, features = ["html"]`, utilisé seulement dans `src/site/render.rs`.

- Les positions dans la source donnent le numéro de ligne de chaque texte : l'identifiant défini sur cette ligne reçoit l'ancre visée par « Défini dans ».
- Le HTML brut présent dans le Markdown est échappé : une page générée ne peut pas exécuter de script venu d'un fichier de conception.
- Les blocs `mermaid` deviennent des diagrammes (voir ADR-0012).

## Conséquences

- ✅ Rendu fidèle de CommonMark et des tableaux GFM.
- ✅ Identifiants reliés et ancrés au bon endroit.
- ⚠️ Trois dépendances indirectes de plus (`bitflags`, `memchr`, `unicase`).
