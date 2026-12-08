# ADR-0003 — Base de données

- **Statut :** proposé
- **Date :** {{DATE}}
- **Décideurs :** à définir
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

À prendre. Le modèle logique de `05-donnees/schema.dbml` est écrit pour PostgreSQL et devra être adapté si une autre option est retenue.

## Conséquences

- ✅ Positives : à compléter après la décision.
- ⚠️ Négatives / compromis : à compléter après la décision.
- 🔁 Ce qu'il faudra réévaluer et quand : quand le volume dépassera ce que l'offre retenue permet.
