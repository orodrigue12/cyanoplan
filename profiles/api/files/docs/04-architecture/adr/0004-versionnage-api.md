# ADR-0004 — Versionnage de l'API

- **Statut :** proposé
- **Date :** {{DATE}}
- **Décideurs :** à définir
- **Réf. :** ENF-004, UC-001, UC-002, UC-003

## Contexte et problème

Des applications clientes que nous ne maîtrisons pas appellent l'API. Une modification du contrat (`06-api/openapi.yaml`) ne doit jamais casser une application existante (ENF-004). Il faut fixer comment une version est exposée et combien de temps une ancienne version reste servie.

## Critères de décision

- Lisibilité pour les équipes qui intègrent l'API.
- Coût de maintenance de plusieurs versions en parallèle.
- Compatibilité avec les outils de génération de clients OpenAPI.

## Options envisagées

1. Version majeure dans le chemin (`/v1/orders`), versions mineures rétrocompatibles.
2. Version dans un en-tête (`Accept: application/vnd.api+json;version=2`).
3. Versionnage par date (`API-Version: 2026-12-01`).

## Décision

À prendre. Option 1 pressentie : c'est déjà la forme de `servers` dans `openapi.yaml`.

## Conséquences

- ✅ Positives : à compléter après la décision.
- ⚠️ Négatives / compromis : à compléter après la décision.
- 🔁 Ce qu'il faudra réévaluer et quand : à la première modification incompatible du contrat.
