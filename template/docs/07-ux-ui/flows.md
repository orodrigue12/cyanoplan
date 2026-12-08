# User flows (navigation entre écrans)

> Réf. : ECR-xxx (parcours.md), UC-xxx

## Flow client — passer et suivre une commande

```mermaid
flowchart TD
  start([Ouverture de l'app]) --> ECR001[ECR-001 Catalogue]
  ECR001 -->|ajouter produit| check{Quantité 1–99 ?}
  check -->|non| err[Message d'erreur RG-001] --> ECR001
  check -->|oui| ECR001
  ECR001 -->|voir panier| ECR002[ECR-002 Panier et total]
  ECR002 -->|soumettre| conf[Confirmation + n° de commande]
  conf --> ECR003[ECR-003 Suivi de commande]
  ECR003 -->|notification « prête »| ECR003
```

## Flow commerçant — traiter une commande

```mermaid
flowchart TD
  notif([Notification nouvelle commande]) --> ECR004[ECR-004 Commandes du jour]
  ECR004 --> ECR005[ECR-005 Détail de la commande]
  ECR005 -->|accepter| ok[Statut ACCEPTED] --> ECR004
  ECR005 -->|refuser| motif[Saisie du motif obligatoire RG-004] --> ECR004
```

## États à concevoir pour chaque écran

Pour chaque ECR : **vide**, **chargement**, **erreur réseau**, **erreur métier**, **succès**, **hors ligne**.
