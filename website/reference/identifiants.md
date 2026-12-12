# Identifiants

Chaque élément de la conception porte un identifiant. Il est défini une seule fois, dans sa source de vérité, et cité partout ailleurs.

| Préfixe | Élément | Exemple | Défini dans |
|---|---|---|---|
| `OBJ` | Objectif métier | `OBJ-01` | `00-vision/vision.md` |
| `PER` | Persona | `PER-01` | `00-vision/personas.md` |
| `EXI` | Exigence fonctionnelle | `EXI-001` | `00-vision/vision.md` |
| `ENF` | Exigence non fonctionnelle | `ENF-001` | `00-vision/vision.md` |
| `RG` | Règle de gestion | `RG-001` | `02-regles-metier/regles.md` |
| `UC` | Cas d'utilisation | `UC-001` | `03-uml/cas-utilisation.md` |
| `ENT` | Entité / agrégat | `ENT-001` | `03-uml/classes.puml` |
| `EVT` | Événement métier | `EVT-001` | `01-domaine/evenements.md` |
| `ECR` | Écran | `ECR-001` | `07-ux-ui/parcours.md` |
| `ADR` | Décision d'architecture | `ADR-0001` | `04-architecture/adr/` |

## Les règles

- Un identifiant n'est **jamais réutilisé**, même après suppression. Un élément supprimé est marqué `[OBSOLÈTE]`.
- `cyano add <type> "Titre"` choisit l'identifiant libre suivant en tenant compte de toutes les citations, même d'éléments disparus.
- Les noms dans le code (classes, tables, endpoints, tests) reprennent ceux de la conception, et chaque test d'une règle porte son identifiant `RG-xxx`.
