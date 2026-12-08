# ADR-0005 — Plateforme de l'application mobile

- **Statut :** proposé
- **Date :** {{DATE}}
- **Décideurs :** à définir
- **Réf. :** ENF-001, ENF-005, ENF-006, UC-003

## Contexte et problème

L'application doit fonctionner sur les téléphones des clients, y compris avec un réseau faible ou absent (ENF-001, ENF-005), et recevoir des notifications push (ENF-006). Le choix de la plateforme conditionne le stockage local, les notifications et le coût de maintenance.

## Critères de décision

- Stockage local fiable pour le suivi hors ligne.
- Notifications push sur Android et iOS.
- Une seule base de code si possible, pour une petite équipe.
- Taille de l'application et performances sur des téléphones d'entrée de gamme.

## Options envisagées

1. Application native (Kotlin et Swift) : meilleures performances, deux bases de code.
2. Framework multiplateforme (Flutter, React Native, Kotlin Multiplatform) : une base de code, accès aux notifications natives.
3. Application web progressive (PWA) : installation sans plateforme de distribution, mais notifications limitées sur iOS.

## Décision

À prendre après un prototype du suivi hors ligne (UC-003) sur un téléphone d'entrée de gamme.

## Conséquences

- ✅ Positives : à compléter après la décision.
- ⚠️ Négatives / compromis : à compléter après la décision.
- 🔁 Ce qu'il faudra réévaluer et quand : à la première version publiée sur les plateformes de distribution d'applications.
