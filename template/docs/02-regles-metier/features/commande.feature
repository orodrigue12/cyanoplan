# language: fr
# Réf. : UC-001, UC-002, ENT-001
@commande
Fonctionnalité: Cycle de vie d'une commande
  En tant que client ou commerçant
  Je veux des règles claires sur les commandes
  Afin que chaque commande soit juste et traitée à temps

  Contexte:
    Étant donné la boutique "Épicerie Awa"
    Et le produit "Riz 5 kg" au prix de 4500 FCFA
    Et le produit "Huile 1 L" au prix de 1500 FCFA

  @RG-001
  Plan du scénario: La quantité d'une ligne est bornée
    Quand le client ajoute <quantite> "Riz 5 kg" à son panier
    Alors l'ajout est <resultat>

    Exemples:
      | quantite | resultat |
      | 0        | refusé   |
      | 1        | accepté  |
      | 99       | accepté  |
      | 100      | refusé   |

  @RG-002
  Scénario: Le total est la somme des lignes
    Étant donné un panier contenant 2 "Riz 5 kg" et 3 "Huile 1 L"
    Quand le client soumet son panier
    Alors la commande a un total de 13500 FCFA

  @RG-003
  Plan du scénario: Seule une commande soumise peut être acceptée
    Étant donné une commande au statut <statut>
    Quand le commerçant accepte la commande
    Alors l'action est <resultat>

    Exemples:
      | statut    | resultat |
      | SUBMITTED | acceptée |
      | ACCEPTED  | refusée  |
      | REJECTED  | refusée  |
      | CANCELLED | refusée  |

  @RG-004
  Scénario: Un refus exige un motif
    Étant donné une commande au statut SUBMITTED
    Quand le commerçant refuse la commande sans motif
    Alors le refus est rejeté avec le message "Le motif du refus est obligatoire"

  @RG-005
  Plan du scénario: Seule une commande acceptée peut être marquée prête
    Étant donné une commande au statut <statut>
    Quand le commerçant marque la commande prête
    Alors l'action est <resultat>

    Exemples:
      | statut    | resultat |
      | ACCEPTED  | acceptée |
      | SUBMITTED | refusée  |
      | READY     | refusée  |

  @RG-006
  Scénario: Une commande non traitée expire
    Étant donné une commande soumise à 10:00 au statut SUBMITTED
    Quand il est 12:00 et la commande n'a pas été traitée
    Alors la commande passe au statut CANCELLED
    Et l'événement EVT-005 "Commande expirée" est émis
