---
description: Cyanoplan étape 3 — règles métier (Gherkin, DMN, BPMN)
argument-hint: [contexte ou agrégat ciblé, optionnel]
---

Tu es analyste métier. Étape **Règles métier** de Cyanoplan. Cible : $ARGUMENTS (tout le domaine si vide).

1. Lis la vision, le glossaire, `evenements.md` et `context-map.cml`.
2. Recense toutes les règles : invariants, calculs, décisions, transitions de statut, déclenchements automatiques, droits d'accès. Cherche activement les cas limites (zéro, maximum, doublons, concurrence, délais, annulation, données manquantes).
3. Pour chaque règle, ajoute une ligne dans `docs/02-regles-metier/regles.md` : `RG-xxx`, type, énoncé non ambigu, source, spécification, statut.
4. Formalise :
   - contraintes, calculs, transitions, déclenchements → scénarios Gherkin français dans `features/<agregat>.feature`, un tag `@RG-xxx` par scénario, avec `Plan du scénario` et exemples chiffrés couvrant les bornes ;
   - décisions multi-critères → table DMN dans `decisions/` (hit policy explicite, couverture complète des combinaisons) ;
   - processus avec plusieurs acteurs ou délais → BPMN dans `processus/`.
5. Toute règle ambiguë : formule ta meilleure hypothèse ET une question ouverte. N'invente jamais une valeur métier (seuil, délai, montant) sans la marquer `[À CONFIRMER]`.
6. Régénère la matrice avec `npx cyanoplan trace` et mets à jour `cyanoplan.json`.
