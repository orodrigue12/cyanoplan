# Catalogue des règles de gestion

> Statut : validated
> Chaque règle a un identifiant unique, une source, et au moins une spécification exécutable (Gherkin) ou une table de décision (DMN).

## Types de règles

| Type | Description | Formalisation recommandée |
|---|---|---|
| Contrainte | Ce qui doit toujours être vrai (invariant) | Gherkin + invariant dans le modèle de classes |
| Calcul | Comment une valeur est obtenue | Gherkin avec `Plan du scénario` (exemples chiffrés) |
| Décision | Choix selon plusieurs conditions | Table DMN |
| Transition | Changement de statut autorisé ou non | Machine à états UML + Gherkin |
| Déclenchement | Action automatique suite à un événement | Gherkin + politique (evenements.md) |

## Règles

| ID | Type | Énoncé | Source | Spécification | Statut |
|---|---|---|---|---|---|
| RG-001 | Contrainte | Une ligne de commande a une quantité entière comprise entre 1 et 99. | Atelier commerçants | `features/commande.feature` | validated |
| RG-002 | Calcul | Le total d'une commande est la somme des (quantité × prix unitaire) de ses lignes, arrondie à l'unité monétaire. | Atelier commerçants | `features/commande.feature` | validated |
| RG-003 | Transition | Seule une commande au statut SUBMITTED peut être acceptée. | Cycle de vie | `features/commande.feature`, `03-uml/etats/commande.puml` | validated |
| RG-004 | Contrainte | Un refus doit toujours comporter un motif non vide. | Atelier commerçants | `features/commande.feature` | validated |
| RG-005 | Transition | Seule une commande ACCEPTED peut être marquée READY. | Cycle de vie | `03-uml/etats/commande.puml` | validated |
| RG-006 | Déclenchement | Une commande SUBMITTED non traitée après 2 h passe automatiquement au statut CANCELLED. | Atelier commerçants | `features/commande.feature` | validated |
| RG-007 | Décision | Les frais de service dépendent du total et du statut de fidélité du client. | Direction | `decisions/frais-service.dmn` | validated |

## Modèle de fiche détaillée (pour les règles complexes)

### RG-007 — Frais de service

- **Énoncé :** les frais de service dépendent du total et du statut de fidélité.
- **Déclencheur :** calcul du total, à la soumission.
- **Données d'entrée :** total de la commande (FCFA), statut de fidélité (`STANDARD`, `FIDELE`).
- **Résultat :** montant des frais (FCFA).
- **Exceptions :** aucune.
- **Exemples :** voir la table `decisions/frais-service.dmn`.
- **Liens :** UC-001, ENT-001.

## Questions ouvertes

- [ ] RG-006 : le délai de 2 h est-il configurable par boutique ?
