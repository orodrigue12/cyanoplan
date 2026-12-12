# Exemple complet : Épicerie en ligne

Un projet Cyanoplan mené jusqu'au bout, du problème aux écrans : prise et suivi de commandes pour les épiceries de quartier.

- **Toutes les couches sont validées** (`cyanoplan status`), sans erreur ni avertissement (`cyanoplan check`).
- **Couverture complète** : chaque règle a sa spécification exécutable, chaque cas d'utilisation son comportement et ses écrans, chaque écran son wireframe, chaque exigence non fonctionnelle son ADR.
- **Décisions prises** : pile technique (ADR-0002), base de données (ADR-0003), accessibilité (ADR-0004).
- La garde passe (`cyanoplan guard`) : on peut coder.

## À essayer

```bash
cyano status examples/epicerie        # avancement et couverture
cyano serve examples/epicerie --open  # le site de la conception, rechargé en direct
cyano graph examples/epicerie         # graphe de traçabilité en Mermaid
```

Ouvre le dossier dans VS Code ou Cursor avec l'extension Cyanoplan : survole `RG-003` dans `docs/02-regles-metier/features/commande.feature`, puis F12 pour aller à sa définition.

Créé avec `cyanoplan init --profile web`, puis complété couche par couche. La CI vérifie à chaque changement que cet exemple reste sans erreur.
