# ADR-0003 — Couleurs avec `anstream` et `anstyle`

- **Statut :** accepté
- **Date :** 2026-12-08

## Contexte et problème

La sortie colore les erreurs, avertissements et informations. Les couleurs doivent disparaître quand la sortie n'est pas un terminal (CI, redirection) et respecter `NO_COLOR`.

## Options envisagées

1. Codes ANSI écrits à la main (comme en v0.1.0).
2. `owo-colors`.
3. `anstream` + `anstyle`.

## Décision

Option retenue : **`anstream` + `anstyle`**. Ces crates sont déjà des dépendances de `clap` : elles n'ajoutent rien au binaire. `anstream` retire les codes ANSI automatiquement (hors terminal, `NO_COLOR`, `TERM=dumb`) et les active sous Windows.

## Conséquences

- ✅ Aucune dépendance de plus ; prise en charge de `NO_COLOR` et `CLICOLOR_FORCE`.
- ⚠️ Comportement légèrement différent de la v0.1.0, qui colorait dès que la sortie était un terminal.
