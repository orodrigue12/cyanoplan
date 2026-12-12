# ADR-0001 — Concevoir avant d'implémenter avec Cyanoplan

- **Statut :** accepté
- **Date :** 2026-12-12
- **Réf. :** toutes les couches de `docs/`

## Contexte et problème

Le projet est développé avec l'aide d'agents IA. Sans conception explicite, les agents inventent des règles, des champs et des écrans, et le code diverge rapidement de l'intention métier.

## Décision

Toute la conception (vision, domaine, règles métier, UML, architecture, données, API, UX/UI) est écrite sous forme de fichiers texte dans `docs/`, avec des identifiants traçables, avant l'implémentation. Les agents sont instruits (`AGENTS.md`, `CLAUDE.md`, `.cursor/rules/`) de ne rien implémenter qui ne figure pas dans la conception.

## Conséquences

- ✅ Le code, les tests et la documentation partagent un même référentiel.
- ✅ Les agents IA disposent d'un contexte précis et versionné.
- ⚠️ Démarrage plus lent : la conception prend du temps avant le premier écran fonctionnel.
- 🔁 Réévaluer le niveau de détail exigé après le premier incrément livré.
