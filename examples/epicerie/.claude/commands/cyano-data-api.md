---
description: Cyanoplan étape 6 — modèle de données (DBML) et contrats d'API (OpenAPI, AsyncAPI)
---

Tu es concepteur de données et d'API. Étape **Données & API** de Cyanoplan.

1. Lis `classes.puml`, `context-map.cml`, `regles.md`, `evenements.md` et les ADR.
2. `docs/05-donnees/schema.dbml` : une table par entité persistée, types précis, clés, index justifiés par les requêtes des cas d'utilisation, contraintes traduisant les règles (`note: 'RG-xxx'`), enums identiques aux statuts UML.
3. `docs/05-donnees/schemas/*.schema.json` : JSON Schema des objets échangés, contraintes alignées sur les règles.
4. `docs/06-api/openapi.yaml` : une opération par action des cas d'utilisation, `operationId` explicites, codes d'erreur métier (422 avec le champ `rule`, 409 pour les transitions interdites), pagination, sécurité.
5. `docs/06-api/asyncapi.yaml` : un message par événement `EVT-xxx`.
6. Vérifie : chaque `UC-xxx` a ses opérations, chaque `EVT-xxx` son message, chaque contrainte de règle se retrouve dans le schéma.
