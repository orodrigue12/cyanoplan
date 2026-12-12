# Serveur MCP

`cyano mcp [dossier]` lance un serveur [Model Context Protocol](https://modelcontextprotocol.io) sur stdio. Il suit la version 2026-07-28 du protocole et reste compatible avec les clients des versions 2024-11-05 à 2025-11-25.

## Outils

| Outil | Paramètres | Rôle | Écrit ? |
|---|---|---|---|
| `check` | — | Vérifications de la conception | non |
| `status` | — | Avancement des couches et couverture | non |
| `get_element` | `id` | Un élément, sa définition et tous ses liens | non |
| `search` | `query`, `type`, `limit` (1 à 500) | Éléments dont l'identifiant ou le titre contient un texte | non |
| `neighbourhood` | `id`, `depth` (1 à 3) | Voisinage d'un élément dans le graphe | non |
| `trace` | `check_only` | Régénère la matrice, ou vérifie seulement qu'elle est à jour | `docs/99-tracabilite/matrice.md` |
| `add` | `type`, `title`, `dry_run` | Ajoute un élément avec l'identifiant libre suivant | sa source de vérité dans `docs/` |

`type` vaut `obj`, `per`, `exi`, `enf`, `rg`, `uc`, `ent`, `evt`, `ecr` ou `adr`.

## Ressources

Chaque fichier de `docs/` est une ressource, d'URI `cyanoplan:///docs/<chemin>` (par exemple `cyanoplan:///docs/02-regles-metier/regles.md`). Le serveur ne sert aucun fichier hors de `docs/`.

## Sécurité

- Le serveur ne fait aucun appel réseau.
- Seuls `add` et `trace` écrivent, et uniquement dans `docs/`.
- Aucun outil ne valide une couche : c'est une décision humaine (`cyano validate`).
