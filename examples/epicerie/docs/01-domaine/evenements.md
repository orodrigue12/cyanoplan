# Événements métier (Event Storming)

> Statut : validated
> Réf. : context-map.cml, RG-003, RG-004, RG-005

Lecture : **Acteur** → **Commande** (intention) → **Agrégat** → **Événement** → **Politique** (réaction automatique).

| ID | Événement (passé composé) | Déclenché par (acteur / commande) | Agrégat | Règles | Politique déclenchée |
|---|---|---|---|---|---|
| EVT-001 | Commande soumise | PER-02 / Soumettre le panier | Commande | RG-001, RG-002 | Notifier le commerçant |
| EVT-002 | Commande acceptée | PER-01 / Accepter | Commande | RG-003 | Notifier le client |
| EVT-003 | Commande prête | PER-01 / Marquer prête | Commande | RG-005 | Notifier le client « à retirer » |
| EVT-004 | Commande refusée | PER-01 / Refuser | Commande | RG-004 | Notifier le client avec le motif |
| EVT-005 | Commande expirée | Système / délai dépassé | Commande | RG-006 | Notifier les deux parties |

## Chronologie (flux nominal)

```mermaid
flowchart LR
  A([Client]) -->|Soumettre| E1[/EVT-001 Commande soumise/]
  E1 --> P1{{Politique : notifier commerçant}}
  B([Commerçant]) -->|Accepter| E2[/EVT-002 Commande acceptée/]
  E2 --> P2{{Politique : notifier client}}
  B -->|Marquer prête| E3[/EVT-003 Commande prête/]
  E3 --> P3{{Politique : notifier retrait}}
```

## Questions ouvertes

- [x] Notifier le client par SMS en plus de l'application ? Non pour le MVP : notification dans l'application seulement.
