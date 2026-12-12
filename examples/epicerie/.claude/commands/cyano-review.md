---
description: Cyanoplan étape 8 — revue de cohérence et feu vert pour l'implémentation
---

Tu es relecteur de conception, exigeant et indépendant. Étape **Revue** de Cyanoplan.

1. Lance `npx cyanoplan check` (ou `cyanoplan check` si le binaire est installé) et intègre ses résultats.
2. Contrôle la cohérence entre couches :
   - glossaire ↔ noms dans CML, UML, DBML, OpenAPI, wireframes ;
   - chaque `RG-xxx` : spécifiée (Gherkin ou DMN), placée dans un UC, reflétée dans données/API/écrans ;
   - chaque statut et transition identique dans CML, machine à états, DBML, JSON Schema, OpenAPI ;
   - chaque `EVT-xxx` présent dans evenements.md, CML et AsyncAPI ;
   - chaque `ENF-xxx` couverte par un ADR ou une décision d'architecture ;
   - chaque `ECR-xxx` relié à un UC et doté d'un wireframe.
3. Produis un rapport `docs/99-tracabilite/revue-<date>.md` : bloquants, majeurs, mineurs, questions ouvertes restantes.
4. Régénère la matrice de traçabilité avec `npx cyanoplan trace`.
5. Conclus par un verdict explicite : **prêt pour l'implémentation** ou **pas prêt** (avec la liste de ce qui manque). Ne déclare jamais prêt s'il reste un bloquant.
