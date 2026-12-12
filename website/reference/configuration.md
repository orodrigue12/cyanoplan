# Configuration

La configuration et l'état de la conception tiennent dans `cyanoplan.json`, à la racine du projet.

```json
{
  "project": "Épicerie en ligne",
  "profile": "web",
  "cyanoplanVersion": "1.0.0",
  "createdAt": "2026-12-12",
  "language": "fr",
  "layers": {
    "00-vision": "validated",
    "01-domaine": "validated",
    "02-regles-metier": "review",
    "03-uml": "draft"
  },
  "statusValues": ["draft", "review", "validated"],
  "checks": {
    "forbidden-term": "error",
    "screen-without-wireframe": "off"
  }
}
```

| Clé | Rôle |
|---|---|
| `project` | Nom du projet, affiché par `status` et sur le site |
| `profile` | Profil choisi à l'`init` ; fixe les couches attendues |
| `cyanoplanVersion` | Version de Cyanoplan qui a créé le projet |
| `createdAt` | Date de création |
| `language` | Langue de la conception (`fr`) |
| `layers` | Statut de chaque couche : `draft`, `review` ou `validated`. Se change avec [`cyano validate`](./commandes#validate) |
| `statusValues` | Statuts possibles d'une couche |
| `checks` | Niveau de chaque [vérification](./verifications) : `error`, `warning`, `info` ou `off` |

`cyano validate` ne réécrit que la valeur de la couche concernée : la mise en forme et les autres clés sont conservées. Un `cyanoplan.json` invalide est signalé par la vérification `config`.

## Variables d'environnement

| Variable | Rôle |
|---|---|
| `CYANOPLAN_PLANTUML` | Commande PlantUML à utiliser pour dessiner les diagrammes du site |
| `PLANTUML_JAR` | Chemin de `plantuml.jar` (avec Java), si `plantuml` n'est pas dans le PATH |
| `CYANOPLAN_BROWSER` | Navigateur (Chrome, Chromium, Edge) utilisé par `export --pdf` |
| `NO_COLOR` | Désactive les couleurs dans le terminal |
