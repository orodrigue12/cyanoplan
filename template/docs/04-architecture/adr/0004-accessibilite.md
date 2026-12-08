# ADR-0004 — Accessibilité des interfaces

- **Statut :** proposé
- **Date :** {{DATE}}
- **Décideurs :** à définir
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

À prendre, en même temps qu'ADR-0002 (la pile technique limite les bibliothèques possibles).

## Conséquences

- ✅ Positives : à compléter après la décision.
- ⚠️ Négatives / compromis : à compléter après la décision.
- 🔁 Ce qu'il faudra réévaluer et quand : à chaque nouvel écran ECR.
