# Les couches et leurs formats

Cyanoplan n'invente aucune syntaxe : chaque couche utilise un format reconnu, avec ses outils et ses extensions d'éditeur. Il y lit les **identifiants** (voir [Identifiants](/reference/identifiants)) pour construire le graphe de traçabilité.

## Où chaque élément est défini

| Élément | Source de vérité |
|---|---|
| `OBJ`, `EXI`, `ENF` | Tableaux et listes de `00-vision/vision.md` |
| `PER` | Titres de `00-vision/personas.md` |
| `EVT` | Tableau de `01-domaine/evenements.md` |
| `RG` | Tableau de `02-regles-metier/regles.md` |
| `UC` | Fiches de `03-uml/cas-utilisation.md` |
| `ENT` | Stéréotypes `<<ENT-001>>` de `03-uml/classes.puml` |
| `ADR` | Un fichier par décision dans `04-architecture/adr/` |
| `ECR` | Inventaire des écrans de `07-ux-ui/parcours.md` |

Toute autre mention d'un identifiant est une **citation** : un lien dans le graphe.

## Ce que Cyanoplan lit dans chaque format

| Format | Fichiers | Ce qui est lu |
|---|---|---|
| Markdown | `*.md` | Tableaux, titres et listes ; une citation part de la ligne, de l'élément de liste ou de la section qui la contient |
| Context Mapper | `*.cml` | Commentaires `// RG-003`, `// EVT-001` ; les blocs `enum` donnent les statuts |
| Gherkin | `*.feature` | Une étiquette `@RG-001` signifie que le scénario teste la règle ; les autres mentions sont des citations |
| DMN, BPMN | `*.dmn`, `*.bpmn` | Attributs `id` et `name`, textes et commentaires ; une décision DMN spécifie ses règles, un processus BPMN les illustre. `RG_007` est accepté pour `RG-007` |
| PlantUML | `*.puml` | Stéréotypes d'entités, notes, libellés, commentaires `'` ; les énumérations et machines à états donnent les statuts ; les wireframes Salt affichent un écran |
| LikeC4 | `*.c4` | Toute mention d'identifiant |
| DBML | `*.dbml` | Notes et commentaires ; les blocs `Enum` donnent les statuts |
| OpenAPI, AsyncAPI | `*.yaml` | `title`, `summary`, `description`, `name`, `operationId` ; une opération expose ses cas d'utilisation, un message AsyncAPI publie son événement |
| JSON Schema | `schemas/*.json` | `title` et `description` ; une propriété `status` avec `enum` donne les statuts |
| Autres | tout fichier texte | Toute mention d'identifiant |

Les **statuts** lus dans les différents formats (par exemple ceux d'une commande) doivent être identiques partout : c'est la vérification `status-mismatch`.

## Les en-têtes

Chaque fichier de conception commence par un en-tête qui donne son statut et ses dépendances :

```markdown
# Règles de gestion

> Statut : validated
> Réf. : glossaire.md, UC-001, UC-002
```

## Questions ouvertes

Une question non tranchée va dans la section « Questions ouvertes » du fichier concerné, sous forme de case à cocher. Les cases non cochées sont signalées par la vérification `open-questions`.

```markdown
## Questions ouvertes

- [ ] Faut-il notifier le client par SMS ?
- [x] Paiement en ligne : hors du MVP.
```
