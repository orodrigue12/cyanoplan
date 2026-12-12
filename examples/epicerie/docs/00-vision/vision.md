# Vision produit — Épicerie en ligne

> Statut : validated · Dernière mise à jour : 2026-12-12
> Réf. : PER-01, PER-02 (personas.md), glossaire.md

## 1. Le problème

Les petits commerçants reçoivent leurs commandes par téléphone et WhatsApp. Les erreurs de saisie et les oublis représentent environ 8 % des commandes, et aucun suivi du statut n'existe pour le client.

## 2. La vision

Pour les épiceries de quartier qui reçoivent leurs commandes par téléphone, Épicerie en ligne est une application de prise de commande qui supprime les erreurs de saisie et dit au client quand venir chercher sa commande. Contrairement aux messageries, elle garde une trace de chaque commande et de son statut.

## 3. Objectifs métier

| ID | Objectif | Indicateur | Cible |
|---|---|---|---|
| OBJ-01 | Réduire les erreurs de commande | % commandes corrigées après validation | < 1 % |
| OBJ-02 | Donner de la visibilité au client | % commandes avec suivi consulté | > 60 % |

## 4. Périmètre

### Dans le périmètre (MVP)
- EXI-001 — Passer une commande depuis un catalogue
- EXI-002 — Valider ou refuser une commande (commerçant)
- EXI-003 — Suivre le statut d'une commande (client)

### Hors périmètre (pour l'instant)
- Paiement en ligne
- Gestion multi-boutiques

## 5. Exigences non fonctionnelles

| ID | Catégorie | Exigence | Mesure |
|---|---|---|---|
| ENF-001 | Performance | Affichage du catalogue | < 1 s au 95ᵉ centile en 3G |
| ENF-002 | Disponibilité | Service accessible | 99,5 % mensuel |
| ENF-003 | Sécurité | Données personnelles | Chiffrées au repos et en transit |
| ENF-004 | Accessibilité | Interfaces | WCAG 2.2 niveau AA |

## 6. Contraintes

- Réseau mobile instable : l'application doit rester utilisable en 3G et sans connexion pendant quelques minutes (ENF-001).
- Interface en français ; montants en francs CFA, sans décimale.
- Données personnelles des clients : consentement explicite et suppression sur demande (ENF-003).
- Budget d'hébergement du pilote : moins de 50 € par mois.

## 7. Hypothèses et risques

| Hypothèse / risque | Impact | Comment le vérifier |
|---|---|---|
| Les clients acceptent de commander dans une application plutôt que par téléphone | OBJ-01 et OBJ-02 inatteignables | Pilote de 4 semaines avec 3 boutiques, part des commandes passées dans l'application |
| Les commerçants traitent les commandes dans la journée | Retards, clients mécontents | Délai médian entre soumission et validation pendant le pilote |
| Le réseau tombe pendant la préparation | Commandes non mises à jour | Tests en 3G simulée et en mode avion (ENF-001) |

## Questions ouvertes

- [x] Paiement en ligne : hors du MVP, réévalué après le pilote.
