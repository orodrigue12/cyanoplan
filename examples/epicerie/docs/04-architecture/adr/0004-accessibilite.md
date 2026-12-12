# ADR-0004 — Accessibilité des interfaces

- **Statut :** accepté
- **Date :** 2026-12-12
- **Décideurs :** équipe produit
- **Réf. :** ENF-004, ECR-001, ECR-002, ECR-003, ECR-004, ECR-005

## Contexte et problème

Les interfaces doivent respecter WCAG 2.2 niveau AA (ENF-004). Le choix des composants d'interface et la façon de vérifier l'accessibilité doivent être fixés avant de dessiner les écrans en haute fidélité.

## Critères de décision

- Contrastes conformes WCAG AA dans `07-ux-ui/tokens.json`.
- Navigation au clavier et lecteurs d'écran pris en charge par les composants.
- Vérification automatisable dans l'intégration continue.

## Options envisagées

1. Bibliothèque de composants accessible existante, adaptée aux design tokens.
2. Composants maison avec audit d'accessibilité à chaque écran.

## Décision

Option 1 : une **bibliothèque de composants accessible existante**, compatible avec la PWA retenue par ADR-0002, habillée avec `07-ux-ui/tokens.json`. Chaque écran passe un contrôle automatique et un test au lecteur d'écran avant sa mise en ligne.

## Conséquences

- ✅ Positives : navigation au clavier, rôles et contrastes conformes WCAG 2.2 AA dès le départ (ENF-004).
- ⚠️ Négatives / compromis : dépendance à une bibliothèque tierce et à son rythme de mise à jour.
- 🔁 Ce qu'il faudra réévaluer et quand : à chaque nouvel écran ECR.
