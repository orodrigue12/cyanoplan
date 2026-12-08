# ADR-0010 — Questions interactives de `init` avec `dialoguer`

- **Statut :** accepté
- **Date :** 2026-12-08

## Contexte et problème

Depuis la v0.4.0, `init` propose plusieurs profils (web, mobile, api, saas, entreprise). Les CLI de référence (`gh repo create`, `npm init`, `cargo generate`) posent les questions manquantes dans le terminal, avec une liste qu'on parcourt aux flèches, et ne demandent rien en CI. Écrire ce menu à la main imposerait de gérer le mode brut du terminal sur Linux, macOS et Windows.

## Options envisagées

1. **Menu numéroté écrit à la main** : aucune dépendance, mais saisie d'un numéro, pas de navigation aux flèches, et gestion des terminaux à refaire.
2. **`dialoguer`** (projet console-rs, très répandu dans les CLI Rust) : invites texte, liste et confirmation ; sans ses options par défaut, il n'ajoute que `console` et `shell-words`.
3. **`inquire`** : rendu plus riche, mais tire `crossterm` et davantage de dépendances.

## Décision

Option 2 : **`dialoguer`** 0.12 avec `default-features = false`, utilisé seulement dans `src/cli/init.rs`.

- Les questions ne sont posées que si l'entrée et la sortie sont des terminaux, qu'il manque `--name` ou `--profile`, et que `--yes` n'est pas donné. Sinon, les valeurs par défaut s'appliquent : la CI, les scripts et les pipes ne sont jamais bloqués.
- Les textes sont en français, y compris la confirmation (`[O/n]`, « oui »), par un thème dédié.

## Conséquences

- ✅ Expérience comparable à `gh` et `npm init`, sur les trois systèmes.
- ✅ Comportement inchangé hors terminal (tests d'intégration, CI).
- ⚠️ Deux dépendances indirectes de plus (`console`, `shell-words`).
