---
name: cyanoplan
description: Lire, compléter et vérifier la conception Cyanoplan de Épicerie en ligne (dossier docs/) avant d'écrire du code. À utiliser dès qu'une tâche touche une règle métier, un cas d'utilisation, une entité, un écran, une API ou une décision d'architecture, ou quand on demande l'état de la conception.
---

# Conception Cyanoplan

La conception de Épicerie en ligne est la source de vérité. Chaque élément a un identifiant (`OBJ-01`, `PER-01`, `EXI-001`, `ENF-001`, `RG-001`, `UC-001`, `ENT-001`, `EVT-001`, `ECR-001`, `ADR-0001`) défini dans un seul fichier de `docs/`. Les règles complètes sont dans `AGENTS.md`.

## Outils

Si le serveur MCP `cyanoplan` est disponible (déclaré dans `.mcp.json`), utilise ses outils plutôt que de relire les fichiers à la main :

| Besoin | Outil MCP | Commande équivalente |
|---|---|---|
| Comprendre un élément et ce qui en dépend | `get_element`, `neighbourhood` | `npx cyanoplan graph` |
| Retrouver un élément par son nom | `search` | — |
| Créer un élément avec le bon identifiant | `add` (essaie d'abord `dry_run`) | `npx cyanoplan add rg "Titre"` |
| Régénérer la matrice de traçabilité | `trace` | `npx cyanoplan trace` |
| Vérifier la conception | `check` | `npx cyanoplan check` |
| Voir l'avancement des couches | `status` | `npx cyanoplan status` |

Sans serveur MCP, utilise les commandes. `cyano` est le raccourci de `cyanoplan`.

## Méthode

1. **Avant de coder**, lis les éléments concernés (`get_element` sur chaque `RG`, `UC`, `ENT`…) et leur voisinage. Si la demande introduit une règle, un champ, un statut ou un écran absent de la conception, propose d'abord l'ajout et attends l'accord de l'humain.
2. **Pour ajouter un élément**, utilise `add` : il choisit l'identifiant libre suivant et l'écrit dans sa source de vérité. Complète ensuite les champs « — » et « à compléter », puis relie l'élément aux autres (règles ↔ scénarios Gherkin, cas d'utilisation ↔ écrans, exigences non fonctionnelles ↔ ADR).
3. **Après chaque modification de `docs/`**, lance `trace` puis `check`, et corrige toutes les erreurs. Les avertissements se corrigent ou se signalent à l'humain.
4. **Avant de rendre la main**, lance `npx cyanoplan guard` : il échoue si la conception a des erreurs, si la matrice n'est pas à jour ou si une couche validée a changé.

## Interdits

- Ne valide jamais une couche (`cyanoplan validate`) : c'est une décision humaine. Ne propose jamais `--force` sans l'accord explicite de l'humain.
- Ne modifie pas à la main le tableau de `docs/99-tracabilite/matrice.md` : il est généré.
- Ne réutilise jamais un identifiant, même supprimé.
- Ne modifie pas un fichier d'une couche validée sans prévenir : la couche doit repasser en revue (`cyanoplan validate <couche> --to review`, avec l'accord de l'humain).
