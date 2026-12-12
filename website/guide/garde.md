# La garde et la CI

## La garde

`cyano guard` répond à une question : peut-on coder sur cette conception ? Elle échoue si :

- la conception a des erreurs (`check`) ;
- la matrice de traçabilité n'est pas à jour (`trace --check`) ;
- avec `--since <ref>`, un fichier d'une couche **validée** a changé depuis cette référence git sans que la couche soit repassée en revue.

```bash
cyano guard
cyano guard --since main
```

## En hook git

```bash
cyano guard --install-hook
```

La garde s'exécute alors avant chaque commit, même si le projet est dans un sous-dossier du dépôt. Un hook existant n'est jamais écrasé sans `--force`.

## Dans GitHub Actions

```yaml
on: pull_request
permissions:
  contents: read
  security-events: write   # seulement avec sarif: true
jobs:
  conception:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: orodrigue12/cyanoplan@v1
        with:
          path: .          # dossier qui contient cyanoplan.json
          sarif: true      # résultats de check dans l'onglet Security
```

L'action lance la garde par rapport à la base de la pull request (`since` pour une autre référence) et peut envoyer le rapport SARIF à GitHub code scanning : chaque problème apparaît alors sur la ligne concernée de la pull request.

| Entrée | Défaut | Rôle |
|---|---|---|
| `path` | `.` | Dossier qui contient `cyanoplan.json` |
| `since` | base de la pull request | Référence git pour la détection des couches validées modifiées |
| `sarif` | `false` | Envoie le rapport de `check` à GitHub code scanning |

## Dans une autre CI

```bash
npx cyanoplan guard --since origin/main
npx cyanoplan check --format sarif > cyanoplan.sarif
```
