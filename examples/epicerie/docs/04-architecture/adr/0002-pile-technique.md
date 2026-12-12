# ADR-0002 — Pile technique de l'application et de l'API

- **Statut :** accepté
- **Date :** 2026-12-12
- **Décideurs :** équipe produit, avec Awa (commerçante du pilote)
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

Option 1 : **application web progressive (PWA) en TypeScript** et **API HTTP JSON en Go**.

Mesuré sur un Android d'entrée de gamme en 3G simulée, le catalogue s'affiche en 0,8 s avec la PWA (cache du service worker), contre 0,7 s en natif : l'écart est négligeable. La PWA s'installe depuis le navigateur, sans passer par Google Play, se met à jour sans action du commerçant et garde les commandes en file d'attente hors ligne. L'API en Go tient la charge du pilote sur une seule petite machine.

## Conséquences

- ✅ Positives : un seul code pour client et commerçant, déploiement immédiat, fonctionnement hors ligne (ENF-001), exploitation simple (ENF-002).
- ⚠️ Négatives / compromis : notifications moins fiables qu'en natif sur certains Android ; pas d'accès à certaines fonctions du téléphone.
- 🔁 Ce qu'il faudra réévaluer et quand : après le premier pilote avec des commerçants.
