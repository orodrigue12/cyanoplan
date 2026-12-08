# ADR-0002 — Pile technique de l'application et de l'API

- **Statut :** proposé
- **Date :** {{DATE}}
- **Décideurs :** à définir
- **Réf. :** ENF-001, ENF-002, UC-001, UC-002

## Contexte et problème

L'application mobile et l'API doivent être choisies avant l'implémentation. Les commerçants utilisent des smartphones Android de milieu de gamme avec une connexion instable (PER-01) : le catalogue doit s'afficher en moins d'une seconde en 3G (ENF-001) et le service doit être disponible 99,5 % du temps (ENF-002).

## Critères de décision

- Temps d'affichage du catalogue en 3G (ENF-001).
- Fonctionnement en connexion instable : cache et file d'envoi hors ligne.
- Disponibilité et facilité d'exploitation (ENF-002).
- Compétences de l'équipe et coût de maintenance.

## Options envisagées

1. Application web progressive (PWA) et API HTTP JSON.
2. Application mobile native Android et API HTTP JSON.
3. Application mobile multiplateforme et API HTTP JSON.

## Décision

À prendre : comparer les options sur les critères ci-dessus, avec une mesure du temps d'affichage du catalogue en 3G pour chacune. Tant que la décision n'est pas acceptée, `model.c4` indique « à définir (ADR-0002) ».

## Conséquences

- ✅ Positives : à compléter après la décision.
- ⚠️ Négatives / compromis : à compléter après la décision.
- 🔁 Ce qu'il faudra réévaluer et quand : après le premier pilote avec des commerçants.
