# Exemple complet : Épicerie en ligne

Un projet Cyanoplan mené jusqu'au bout, du problème aux écrans : la prise et le suivi de commandes pour les épiceries de quartier.

<a class="demo-link" href="/cyanoplan/demo/" target="_blank" rel="noopener">Ouvrir la démo : le site de la conception ↗</a>

- **Les huit couches sont validées**, sans erreur ni avertissement.
- **La couverture est complète** : chaque règle a sa spécification exécutable, chaque cas d'utilisation son comportement et ses écrans, chaque écran son wireframe, chaque exigence non fonctionnelle son ADR.
- **Les décisions sont prises** : pile technique, base de données, accessibilité.
- **La garde passe** : on peut coder.

La démo est produite par `cyano export` à chaque publication de cette documentation ; la suite de tests vérifie que l'exemple reste complet.

## Le parcourir

```bash
git clone https://github.com/orodrigue12/cyanoplan
cd cyanoplan/examples/epicerie
cyano status          # avancement et couverture
cyano serve --open    # le site de la conception
cyano graph           # le graphe de traçabilité en Mermaid
```

Quelques points d'entrée :

- [La vision](https://github.com/orodrigue12/cyanoplan/blob/main/examples/epicerie/docs/00-vision/vision.md) : le problème, les objectifs, le périmètre.
- [Les règles de gestion](https://github.com/orodrigue12/cyanoplan/blob/main/examples/epicerie/docs/02-regles-metier/regles.md) et [leurs scénarios Gherkin](https://github.com/orodrigue12/cyanoplan/blob/main/examples/epicerie/docs/02-regles-metier/features/commande.feature).
- [Le cycle de vie d'une commande](https://github.com/orodrigue12/cyanoplan/blob/main/examples/epicerie/docs/03-uml/etats/commande.puml) en PlantUML.
- [La décision sur la pile technique](https://github.com/orodrigue12/cyanoplan/blob/main/examples/epicerie/docs/04-architecture/adr/0002-pile-technique.md).
- [La matrice de traçabilité](https://github.com/orodrigue12/cyanoplan/blob/main/examples/epicerie/docs/99-tracabilite/matrice.md), générée par `cyano trace`.

Ouvre le dossier dans VS Code ou Cursor avec l'extension Cyanoplan, survole `RG-003` dans un scénario Gherkin, puis F12 pour aller à sa définition.
