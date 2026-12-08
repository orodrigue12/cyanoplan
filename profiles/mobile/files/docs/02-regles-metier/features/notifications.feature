# language: fr
# Réf. : UC-003, ENT-001, ENF-006
@notifications
Fonctionnalité: Notifications de suivi de commande
  En tant que client
  Je veux être prévenu quand ma commande change de statut
  Afin de savoir quand la retirer sans ouvrir l'application

  Contexte:
    Étant donné une commande SUBMITTED du client "Awa"

  @RG-008
  Scénario: Le client est notifié de l'acceptation
    Étant donné que le client a autorisé les notifications
    Quand le commerçant accepte la commande
    Alors le client reçoit une notification « Commande acceptée »

  @RG-008
  Scénario: Pas de notification sans autorisation
    Étant donné que le client a refusé les notifications
    Quand le commerçant accepte la commande
    Alors aucune notification n'est envoyée
    Et le nouveau statut est visible dans le suivi
