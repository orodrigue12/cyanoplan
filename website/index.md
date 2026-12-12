---
layout: home
hero:
  name: Cyanoplan
  text: Le plan avant le code
  tagline: Concevoir toute l'application avant la première ligne de code, en fichiers texte versionnés que Claude Code, Cursor et VS Code savent lire, compléter et vérifier.
  actions:
    - theme: brand
      text: Démarrer
      link: /guide/demarrage
    - theme: alt
      text: Voir la démo
      link: /exemple
features:
  - title: Huit couches, un seul dépôt
    details: Vision, domaine, règles métier, UML, architecture, données, API et UX/UI, chacune dans un format texte reconnu (Gherkin, PlantUML, LikeC4, DBML, OpenAPI…).
  - title: Traçable de bout en bout
    details: Chaque élément porte un identifiant (RG-001, UC-001, ECR-001…). Cyanoplan en tire un graphe, vérifie qu'il ne manque rien et régénère la matrice de traçabilité.
  - title: Fait pour les agents IA
    details: Instructions pour Claude Code, Cursor et les autres agents, un serveur MCP et une garde qui refuse de coder sur une conception incomplète.
  - title: Partout où tu travailles
    details: Un binaire unique et hors ligne, une extension VS Code et Cursor, un site statique et un PDF de la conception, une GitHub Action.
---

## Pourquoi « Cyanoplan » ?

Au XIXᵉ siècle, les architectes reproduisaient leurs plans par **cyanotype** : les tirages bleus, les *blueprints*. Aucun bâtiment ne se construisait sans eux. Cyanoplan applique ce principe au logiciel : la conception complète précède l'implémentation, et elle vit à côté du code.

```bash
npx cyanoplan init mon-projet --name "Mon Projet"
cd mon-projet
npx cyanoplan check
```
