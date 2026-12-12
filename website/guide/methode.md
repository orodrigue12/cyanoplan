# La méthode

## La règle d'or

> **Aucune ligne de code ne s'écrit sans une conception validée.**
> Toute règle métier implémentée doit exister dans `docs/02-regles-metier/`. Si elle n'y est pas, on l'y ajoute d'abord.

Les agents IA reçoivent cette règle dans `AGENTS.md`, `CLAUDE.md` et `.cursor/rules/`. [La garde](./garde) la fait respecter dans git et en CI.

## L'ordre de conception

```text
Vision ─► Domaine ─► Règles métier ─► UML ─► Architecture ─► Données & API ─► UX/UI ─► Revue ─► Implémentation
```

| Couche | Ce qu'on modélise | Format |
|---|---|---|
| 00 · Vision | Problème, objectifs, périmètre, personas, glossaire | Markdown |
| 01 · Domaine | Contextes délimités, agrégats, événements métier | Context Mapper (`.cml`), Markdown |
| 02 · Règles métier | Règles de gestion, décisions, processus | Gherkin (`.feature`), DMN, BPMN |
| 03 · UML | Cas d'utilisation, classes, séquences, états, activités | PlantUML (`.puml`) |
| 04 · Architecture | Modèle C4, décisions d'architecture | LikeC4 (`.c4`), ADR |
| 05 · Données | Modèle de données, schémas | DBML, JSON Schema |
| 06 · API | Contrats synchrones et asynchrones | OpenAPI 3.1, AsyncAPI 3 |
| 07 · UX/UI | Parcours, flows, wireframes, design tokens | Mermaid, PlantUML Salt, DTCG JSON |

On peut revenir en arrière à tout moment, mais une couche ne se [valide](./validation) que si elle est sans erreur ni avertissement et que les précédentes sont validées.

## Tout est texte

Chaque fichier se lit dans un éditeur, se relit dans une pull request et se fusionne comme du code. Les diagrammes sont toujours écrits en texte (PlantUML, Mermaid, LikeC4, DBML) : jamais une image seule. Les agents IA lisent et écrivent ces fichiers aussi bien que les humains.

## Une source de vérité par élément

Chaque élément (une règle, un cas d'utilisation, un écran…) porte un [identifiant](/reference/identifiants) et est **défini dans un seul fichier**. Les autres fichiers le **citent**. Cyanoplan relie ces citations en un [graphe de traçabilité](./tracabilite) et signale ce qui manque.

## Les commandes Claude Code

Chaque étape a sa commande dans `.claude/commands/` :

| Commande | Rôle |
|---|---|
| `/cyano-vision` | Rédige la vision, les personas et le glossaire à partir de ton idée |
| `/cyano-domain` | Découpe le domaine (DDD), agrégats, événements |
| `/cyano-rules` | Extrait et formalise les règles métier en Gherkin, DMN, BPMN |
| `/cyano-uml` | Produit les diagrammes UML cohérents avec le domaine et les règles |
| `/cyano-architecture` | Modèle C4 et ADR |
| `/cyano-data-api` | Schéma DBML, OpenAPI, AsyncAPI |
| `/cyano-ux` | Parcours, flows, wireframes, design tokens |
| `/cyano-review` | Audit de cohérence et de traçabilité avant l'implémentation |

Dans Cursor, les mêmes consignes sont chargées par `.cursor/rules/cyanoplan.mdc` ; les autres agents lisent `AGENTS.md`.
