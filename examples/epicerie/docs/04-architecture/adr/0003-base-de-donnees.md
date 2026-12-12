# ADR-0003 — Base de données

- **Statut :** accepté
- **Date :** 2026-12-12
- **Décideurs :** équipe produit
- **Réf. :** ENF-002, ENF-003, ENT-001, RG-001, RG-004

## Contexte et problème

Les commandes (ENT-001) doivent être enregistrées de façon fiable, avec des contraintes qui traduisent les règles (quantité entre 1 et 99, RG-001 ; motif obligatoire en cas de refus, RG-004). Les données personnelles doivent être chiffrées au repos et en transit (ENF-003) et le service disponible 99,5 % du temps (ENF-002).

## Critères de décision

- Transactions et contraintes d'intégrité (CHECK, clés étrangères) pour les règles.
- Chiffrement au repos et en transit (ENF-003).
- Sauvegardes et reprise après incident (ENF-002).
- Offre d'hébergement disponible dans la région des utilisateurs.

## Options envisagées

1. Base relationnelle PostgreSQL gérée.
2. Base relationnelle MySQL gérée.
3. Base documentaire gérée.

## Décision

Option 1 : **PostgreSQL gérée**, chiffrée au repos, connexions TLS obligatoires, sauvegarde quotidienne et restauration à un instant donné sur 7 jours. Le modèle logique de `05-donnees/schema.dbml` s'applique tel quel ; les règles RG-001 et RG-004 y sont des contraintes CHECK.

## Conséquences

- ✅ Positives : intégrité garantie par la base, chiffrement et sauvegardes fournis par l'hébergeur (ENF-002, ENF-003).
- ⚠️ Négatives / compromis : coût mensuel fixe même à faible charge ; migrations de schéma à versionner.
- 🔁 Ce qu'il faudra réévaluer et quand : quand le volume dépassera ce que l'offre retenue permet.
