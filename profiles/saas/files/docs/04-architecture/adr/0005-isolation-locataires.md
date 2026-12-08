# ADR-0005 — Isolation des données des locataires

- **Statut :** proposé
- **Date :** {{DATE}}
- **Décideurs :** à définir
- **Réf. :** ENF-003, ENF-005, ENF-006, RG-008, ENT-002

## Contexte et problème

Plusieurs boutiques (locataires) partagent le même service. Les données d'une boutique ne doivent jamais être visibles par une autre (ENF-005, RG-008), et l'ajout d'un locataire doit être automatique (ENF-006). Le modèle d'isolation fixe le schéma de données, les migrations et le coût d'exploitation.

## Critères de décision

- Garantie d'isolation, vérifiable par des tests automatisés.
- Coût par locataire et nombre de locataires visé.
- Simplicité des migrations de schéma.
- Possibilité d'exporter ou de supprimer les données d'un locataire.

## Options envisagées

1. Base partagée, colonne `shop_id` sur chaque table et sécurité au niveau des lignes (row-level security).
2. Un schéma de base de données par locataire.
3. Une base de données par locataire.

## Décision

À prendre, avec ADR-0003 (base de données). Option 1 pressentie pour le MVP : coût le plus bas et migrations uniques.

## Conséquences

- ✅ Positives : à compléter après la décision.
- ⚠️ Négatives / compromis : à compléter après la décision.
- 🔁 Ce qu'il faudra réévaluer et quand : au-delà de 1 000 locataires, ou si un locataire exige une base dédiée.
