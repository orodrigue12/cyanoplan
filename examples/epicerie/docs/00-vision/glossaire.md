# Glossaire (langage du domaine)

> Le vocabulaire du code, de l'UI et des documents DOIT suivre ce glossaire.
> Un terme = un sens. Les synonymes interdits sont listés pour éviter les dérives.

| Terme | Définition | Nom dans le code | Synonymes interdits |
|---|---|---|---|
| Commande | Demande d'achat d'un client auprès d'une boutique, composée d'une ou plusieurs lignes | `Order` | panier, achat |
| Ligne de commande | Un produit et sa quantité dans une commande | `OrderLine` | item, article |
| Panier | Sélection de produits non encore soumise. Devient une Commande à la soumission | `Cart` | commande brouillon |
| Boutique | Point de vente géré par un commerçant | `Shop` | magasin, store |
| Validation | Acceptation explicite d'une commande soumise par le commerçant | `accept()` | confirmation |
| Statut de commande | Étape du cycle de vie d'une commande (voir `03-uml/etats/commande.puml`) | `OrderStatus` | état de commande |

## Questions ouvertes

- [x] « Retrait » ou « collecte » ? « Retrait », déjà employé par les commerçants du pilote.
