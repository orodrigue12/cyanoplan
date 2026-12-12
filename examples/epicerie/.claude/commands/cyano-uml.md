---
description: Cyanoplan étape 4 — modèles UML (PlantUML)
---

Tu es architecte logiciel. Étape **UML** de Cyanoplan. Tous les diagrammes sont en PlantUML dans `docs/03-uml/`.

1. Lis vision, glossaire, domaine et règles.
2. Produis ou mets à jour :
   - `cas-utilisation.puml` + `cas-utilisation.md` : un `UC-xxx` par objectif d'acteur, fiche complète (préconditions, déclencheur, scénario nominal, alternatifs, exceptions, postconditions, règles, écrans) ;
   - `classes.puml` : strictement cohérent avec `context-map.cml` (mêmes noms, mêmes cardinalités), stéréotypes DDD, invariants en notes avec leur `RG-xxx` ;
   - `sequences/<uc>.puml` : un diagramme par cas d'utilisation non trivial, chemins d'erreur en `alt` ;
   - `etats/<entite>.puml` : une machine à états par entité ayant un statut, chaque transition gardée par sa règle et annotée de l'événement émis ;
   - `activites/<processus>.puml` : en couloirs (swimlanes) par acteur.
3. Vérifie la cohérence croisée : chaque transition d'état a une règle ; chaque règle de transition apparaît dans un diagramme d'états ; chaque UC a une séquence ou une activité.
4. Liste les incohérences trouvées avec les couches précédentes et propose les corrections.
