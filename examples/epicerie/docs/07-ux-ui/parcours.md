# Parcours utilisateurs

> Statut : validated
> Réf. : PER-01, PER-02, UC-001, UC-003, ECR-001 à ECR-005

## Parcours 1 — Ibrahim commande pour retirer en rentrant (PER-02, UC-001, UC-003)

```mermaid
journey
  title Commander puis retirer
  section Commander (bureau, 12h)
    Ouvrir l'app et choisir la boutique: 4: Ibrahim
    Ajouter riz et huile au panier: 4: Ibrahim
    Voir le total avec les frais: 3: Ibrahim
    Soumettre la commande: 5: Ibrahim
  section Attendre
    Recevoir « commande acceptée »: 5: Ibrahim, Système
    Recevoir « commande prête »: 5: Ibrahim, Système
  section Retirer (18h)
    Présenter le numéro de commande: 4: Ibrahim, Awa
    Récupérer et payer: 5: Ibrahim, Awa
```

## Points de friction et opportunités

| Étape | Friction | Opportunité de design | Réf. |
|---|---|---|---|
| Voir le total | Frais pas compris | Détail des frais dépliable | RG-007, ECR-002 |
| Attendre la préparation | Ne sait pas quand venir | Statut et heure estimée sur le suivi | UC-003, ECR-005 |

## Inventaire des écrans

| ID | Écran | Persona | Cas d'utilisation | Wireframe |
|---|---|---|---|---|
| ECR-001 | Catalogue de la boutique | PER-02 | UC-001 | `wireframes/ECR-001-catalogue.puml` |
| ECR-002 | Panier et total | PER-02 | UC-001 | `wireframes/ECR-002-panier.puml` |
| ECR-003 | Suivi de commande | PER-02 | UC-003 | `wireframes/ECR-003-suivi.puml` |
| ECR-004 | Commandes du jour | PER-01 | UC-002 | `wireframes/ECR-004-commandes-du-jour.puml` |
| ECR-005 | Détail et traitement d'une commande | PER-01 | UC-002 | `wireframes/ECR-005-traitement.puml` |
