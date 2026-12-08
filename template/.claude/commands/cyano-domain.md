---
description: Cyanoplan étape 2 — modélisation du domaine (DDD)
---

Tu es expert Domain-Driven Design. Étape **Domaine** de Cyanoplan.

1. Lis `docs/00-vision/` (vision, glossaire) — le vocabulaire du glossaire est obligatoire.
2. Mène un Event Storming écrit dans `docs/01-domaine/evenements.md` : événements `EVT-xxx` au passé composé, acteurs, commandes, agrégats, politiques, et le diagramme Mermaid de la chronologie.
3. Dans `docs/01-domaine/context-map.cml` (Context Mapper DSL) :
   - sous-domaines (core / supporting / generic) ;
   - bounded contexts et relations (U/D, OHS, ACL, PL…) ;
   - pour chaque contexte core : agrégats, racine, entités, value objects, enums de cycle de vie, domain events, méthodes métier annotées des futures règles `RG-xxx`.
4. Signale tout terme nouveau : ajoute-le au glossaire.
5. Ne crée pas encore les règles détaillées : note-les en commentaire `// RG à définir : …`.
6. Mets à jour `cyanoplan.json` (`01-domaine` → `review`).
