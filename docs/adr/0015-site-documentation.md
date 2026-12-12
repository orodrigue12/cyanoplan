# ADR-0015 — Site de documentation avec VitePress

- **Statut :** accepté
- **Date :** 2026-12-12

## Contexte et problème

La v1.0 a besoin d'une documentation complète, en ligne et consultable : guide, référence des commandes et des vérifications, intégrations, exemple. Le README ne suffit plus, et la référence des commandes doit rester identique à l'aide intégrée (`--help`).

## Options envisagées

1. **Le site produit par `cyanoplan export`** : déjà disponible, mais fait pour une conception, pas pour un guide (pas de navigation par chapitres ni de recherche plein texte).
2. **mdBook** (Rust) : simple, mais thème et recherche limités, et peu de composants (onglets de code, encadrés).
3. **VitePress** : Markdown, recherche locale sans service externe, onglets de code, thème clair et sombre, site statique pour GitHub Pages.
4. **Docusaurus** : complet, mais React et beaucoup plus de dépendances.

## Décision

Option 3 : **VitePress** (version fixée) dans `website/`, en français.

- C'est une dépendance de développement du site seulement : ni le binaire, ni le paquet npm, ni le crate n'en dépendent.
- La référence des commandes et celle des vérifications sont **générées par les tests** à partir de l'aide intégrée et des vérifications (`UPDATE_GOLDEN=1 cargo test --test cli`) ; un test échoue si elles divergent.
- La démo est le site de l'exemple complet (`examples/epicerie`) produit par `cyanoplan export`, publié sous `/demo/`.
- Publication sur GitHub Pages par `.github/workflows/docs.yml` ; la CI construit le site à chaque pull request (liens morts compris).

## Conséquences

- ✅ La documentation suit le code : une commande ou une vérification ajoutée sans sa documentation fait échouer les tests.
- ✅ La démo montre Cyanoplan sur un vrai projet, toujours à jour.
- ⚠️ Node est nécessaire pour construire le site (pas pour utiliser Cyanoplan).
