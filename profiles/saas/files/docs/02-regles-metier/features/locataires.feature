# language: fr
# Réf. : UC-001, UC-002, UC-003, ENT-001, ENT-002, ENF-005
@locataires
Fonctionnalité: Isolation des locataires et abonnement
  En tant qu'exploitant du service
  Je veux que chaque boutique ne voie que ses propres commandes
  Afin de garantir la confidentialité entre locataires

  Contexte:
    Étant donné la boutique "Épicerie Awa" avec un abonnement actif
    Et la boutique "Boutique Kader" avec un abonnement actif
    Et une commande SUBMITTED de "Épicerie Awa"

  @RG-008
  Scénario: Une boutique ne voit pas les commandes d'une autre
    Quand le commerçant de "Boutique Kader" consulte ses commandes du jour
    Alors la commande de "Épicerie Awa" n'apparaît pas

  @RG-008
  Scénario: Un accès direct à la commande d'une autre boutique est refusé
    Quand le commerçant de "Boutique Kader" ouvre la commande de "Épicerie Awa"
    Alors l'accès est refusé comme si la commande n'existait pas

  @RG-009
  Scénario: Une boutique suspendue ne reçoit plus de commandes
    Étant donné que l'abonnement de "Boutique Kader" est suspendu
    Quand un client soumet un panier à "Boutique Kader"
    Alors la soumission est refusée
    Et le client est informé que la boutique est indisponible
