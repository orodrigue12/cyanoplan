# Fiches des cas d'utilisation

> Diagramme : `cas-utilisation.puml`

## UC-001 — Passer une commande

| Champ | Contenu |
|---|---|
| Acteur principal | Client (PER-02) |
| Objectif | Soumettre une commande à une boutique |
| Préconditions | Le client est identifié ; la boutique est ouverte |
| Déclencheur | Le client valide son panier |
| Postconditions (succès) | Une commande SUBMITTED existe ; EVT-001 émis |
| Règles | RG-001, RG-002, RG-007 |
| Écrans | ECR-001 Catalogue, ECR-002 Panier |
| Séquence | `sequences/passer-commande.puml` |

**Scénario nominal**
1. Le client consulte le catalogue de la boutique.
2. Il ajoute des produits à son panier (RG-001).
3. Le système affiche le total et les frais (RG-002, RG-007).
4. Le client soumet le panier.
5. Le système crée la commande au statut SUBMITTED et notifie le commerçant.

**Scénarios alternatifs**
- 2a. Quantité hors bornes → message d'erreur, ligne non ajoutée (RG-001).
- 4a. Produit devenu indisponible entre-temps → le système retire la ligne et en informe le client.

**Exigences spécifiques** : ENF-001.

## UC-002 — Traiter une commande

<!-- Même structure -->

## UC-003 — Suivre une commande

<!-- Même structure -->

## UC-004 — Expirer les commandes non traitées

<!-- Même structure -->
