# language: fr
# Réf. : UC-002, UC-004, ENT-001, ENF-005, ENF-006
@habilitations
Fonctionnalité: Habilitations et journal d'audit
  En tant que responsable de la conformité
  Je veux que seules les personnes habilitées agissent sur les commandes
  Afin de pouvoir rendre compte de chaque décision

  Contexte:
    Étant donné la boutique "Épicerie Awa"
    Et une commande SUBMITTED de "Épicerie Awa"

  @RG-008
  Scénario: Un commerçant de la boutique accepte la commande
    Étant donné un utilisateur avec le rôle Commerçant de "Épicerie Awa"
    Quand il accepte la commande
    Alors la commande passe au statut ACCEPTED

  @RG-008
  Scénario: Un utilisateur sans le rôle ne peut pas agir
    Étant donné un utilisateur avec le rôle Client
    Quand il tente d'accepter la commande
    Alors l'action est refusée
    Et la commande reste au statut SUBMITTED

  @RG-009
  Scénario: Le changement de statut est inscrit au journal d'audit
    Étant donné un utilisateur "Awa" avec le rôle Commerçant de "Épicerie Awa"
    Quand il accepte la commande
    Alors le journal d'audit contient une entrée avec l'auteur "Awa", l'ancien statut SUBMITTED et le nouveau statut ACCEPTED
