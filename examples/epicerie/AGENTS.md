# Instructions pour les agents IA — Épicerie en ligne

Ce projet suit le framework **Cyanoplan** : la conception complète précède l'implémentation.
Ces instructions s'appliquent à tout agent (Claude Code, Cursor, Copilot, Codex, Gemini…).

## Règle d'or

**Aucun code de production n'est écrit tant que la conception correspondante n'existe pas et n'est pas validée.**

- Toute règle métier implémentée DOIT exister dans `docs/02-regles-metier/` avec un identifiant `RG-xxx`.
- Si une demande introduit une règle absente : proposer d'abord la règle (Gherkin + entrée dans `regles.md`), attendre validation, puis implémenter.
- Ne jamais inventer silencieusement une règle, un champ, un statut ou un écran : le signaler et l'ajouter à la conception.

## Où trouver quoi

| Besoin | Source de vérité |
|---|---|
| Pourquoi le produit existe, périmètre | `docs/00-vision/vision.md` |
| Sens exact d'un terme | `docs/00-vision/glossaire.md` (le vocabulaire du code DOIT suivre le glossaire) |
| Découpage du domaine, agrégats | `docs/01-domaine/context-map.cml` |
| Règles de gestion | `docs/02-regles-metier/regles.md` + `features/*.feature` |
| Tables de décision | `docs/02-regles-metier/decisions/*.dmn` |
| Processus métier | `docs/02-regles-metier/processus/*.bpmn` |
| Modèles UML | `docs/03-uml/**/*.puml` |
| Architecture | `docs/04-architecture/model.c4` + `adr/` |
| Données | `docs/05-donnees/schema.dbml` |
| Contrats d'API | `docs/06-api/openapi.yaml`, `asyncapi.yaml` |
| Écrans et UX | `docs/07-ux-ui/` |
| Liens entre tout ça | `docs/99-tracabilite/matrice.md` |

## Conventions

- Identifiants : `OBJ-01`, `PER-01`, `EXI-001`, `ENF-001`, `RG-001`, `UC-001`, `ENT-001`, `EVT-001`, `ECR-001`, `ADR-0001`.
- Chaque fichier de conception commence par un en-tête indiquant ses identifiants et ses dépendances (`Réf. :`).
- Un identifiant n'est jamais réutilisé ; un élément supprimé est marqué `[OBSOLÈTE]`. Pour créer un élément avec l'identifiant libre suivant : `npx cyanoplan add rg "Titre"` (types : obj, per, exi, enf, rg, uc, ent, evt, ecr, adr).
- Les diagrammes sont **toujours** en texte (PlantUML, Mermaid, LikeC4, DBML). Pas d'image seule.
- Toute décision technique structurante produit un ADR dans `docs/04-architecture/adr/`.
- Après chaque modification de conception, régénérer `docs/99-tracabilite/matrice.md` avec `npx cyanoplan trace` (le tableau ne se modifie pas à la main).

## Outils

- Le serveur MCP `cyanoplan` (déclaré dans `.mcp.json` et `.cursor/mcp.json`, lancé par `npx cyanoplan mcp`) donne accès à la conception : `get_element`, `search`, `neighbourhood`, `add`, `trace`, `check`, `status`. Préfère-le à la relecture des fichiers.
- `npx cyanoplan guard` est la garde avant le code : il échoue si la conception a des erreurs, si la matrice n'est pas à jour ou, avec `--since <ref>`, si une couche validée a changé. Lance-le avant de rendre la main.
- `cyano` est le raccourci de `cyanoplan`.

## Ordre de conception

1. Vision → 2. Domaine → 3. Règles métier → 4. UML → 5. Architecture → 6. Données & API → 7. UX/UI → 8. Revue (`npx cyanoplan check`)

On peut revenir en arrière à tout moment, mais une étape ne se valide pas si la précédente contredit. `npx cyanoplan status` montre l'avancement ; `npx cyanoplan validate <couche>` ne valide une couche que si elle est sans erreur ni avertissement et que les précédentes sont validées. Ne jamais valider une couche avec `--force` sans l'accord explicite de l'humain.

## Pendant l'implémentation

- Chaque scénario Gherkin devient un test automatisé portant le même identifiant `RG-xxx`.
- Les noms de classes, tables et endpoints reprennent ceux de la conception.
- Un écart entre code et conception est un bug : corriger l'un ou l'autre, jamais laisser diverger.
