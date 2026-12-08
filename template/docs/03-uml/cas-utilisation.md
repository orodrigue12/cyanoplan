# Fiches des cas d'utilisation

> Diagramme : `cas-utilisation.puml`
> Les lignes **Exigences**, **Règles**, **Entités** et **Écrans** de chaque fiche alimentent la matrice de traçabilité (`npx cyanoplan trace`).

## UC-001 — Passer une commande

| Champ | Contenu |
|---|---|
| Acteur principal | Client (PER-02) |
| Objectif | Soumettre une commande à une boutique |
| Exigences | EXI-001 |
| Préconditions | Le client est identifié ; la boutique est ouverte |
| Déclencheur | Le client valide son panier |
| Postconditions (succès) | Une commande SUBMITTED existe ; EVT-001 émis |
| Règles | RG-001, RG-002, RG-007 |
| Entités | ENT-001, ENT-003 |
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

| Champ | Contenu |
|---|---|
| Acteur principal | Commerçant (PER-01) |
| Objectif | Accepter ou refuser une commande soumise, puis la préparer |
| Exigences | EXI-002 |
| Préconditions | Le commerçant est identifié ; une commande SUBMITTED existe pour sa boutique |
| Déclencheur | Notification d'une nouvelle commande (EVT-001) |
| Postconditions (succès) | La commande est READY (EVT-002 puis EVT-003 émis), ou REJECTED avec un motif (EVT-004 émis) |
| Règles | RG-003, RG-004, RG-005 |
| Entités | ENT-001 |
| Écrans | ECR-004 Commandes du jour, ECR-005 Détail de la commande |
| Activité | `activites/traiter-commande.puml` |

**Scénario nominal**
1. Le commerçant ouvre la liste des commandes du jour.
2. Il ouvre une commande au statut SUBMITTED.
3. Il accepte la commande (RG-003) ; le client est notifié.
4. Il prépare la commande puis la marque prête (RG-005) ; le client est notifié.

**Scénarios alternatifs**
- 3a. Un produit manque → le commerçant saisit un motif et refuse la commande (RG-004) ; le client est notifié avec le motif.
- 3b. La commande n'est plus au statut SUBMITTED (déjà traitée ou expirée) → l'action est refusée (RG-003).

**Exigences spécifiques** : ENF-002.

## UC-003 — Suivre une commande

| Champ | Contenu |
|---|---|
| Acteur principal | Client (PER-02) |
| Objectif | Savoir où en est sa commande et quand la retirer |
| Exigences | EXI-003 |
| Préconditions | Le client a soumis une commande |
| Déclencheur | Le client ouvre le suivi, ou reçoit une notification de changement de statut |
| Postconditions (succès) | Le statut courant de la commande est affiché |
| Règles | — |
| Entités | ENT-001 |
| Écrans | ECR-003 Suivi de commande |
| Séquence | `sequences/suivre-commande.puml` |

**Scénario nominal**
1. Le client ouvre le suivi de sa commande.
2. Le système affiche le statut, le total et, si la commande est refusée, le motif.

**Scénarios alternatifs**
- 1a. Commande introuvable → message d'erreur.
- 2a. Hors connexion → le dernier statut connu est affiché avec sa date.

**Exigences spécifiques** : ENF-001.

## UC-004 — Expirer les commandes non traitées

| Champ | Contenu |
|---|---|
| Acteur principal | Horloge système |
| Objectif | Annuler les commandes que personne n'a traitées à temps |
| Exigences | — (traitement automatique) |
| Préconditions | Des commandes SUBMITTED existent depuis plus de 2 h |
| Déclencheur | Passage périodique de l'horloge système |
| Postconditions (succès) | Chaque commande concernée est CANCELLED ; EVT-005 émis |
| Règles | RG-006 |
| Entités | ENT-001 |
| Écrans | — (traitement automatique) |
| Séquence | `sequences/expirer-commandes.puml` |

**Scénario nominal**
1. L'horloge système déclenche le traitement.
2. Le système recherche les commandes SUBMITTED soumises depuis plus de 2 h (RG-006).
3. Il les passe au statut CANCELLED et émet EVT-005 pour chacune.

**Scénarios alternatifs**
- 2a. Aucune commande concernée → rien n'est fait.

**Exigences spécifiques** : ENF-002.
