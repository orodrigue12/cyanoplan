# Traçabilité

## Le graphe

`cyano check` lit tous les fichiers de `docs/` et construit un graphe : chaque élément est un nœud, défini dans sa source de vérité ; chaque citation est un lien typé (une règle **spécifiée** par un scénario, un cas d'utilisation **illustré** par une séquence, un écran **affiché** par un wireframe, une opération qui **expose** un cas d'utilisation…).

```bash
cyano graph > graphe.mmd        # le graphe en Mermaid
cyano graph --format json       # le même graphe en JSON
```

## Les vérifications

Sur ce graphe, `check` applique [18 vérifications](/reference/verifications) : identifiants en double ou inconnus, règles sans spécification exécutable, cas d'utilisation sans comportement ni écran, exigences non fonctionnelles sans ADR, termes interdits du glossaire, statuts incohérents entre formats…

```bash
cyano check                    # rapport lisible
cyano check --format json      # pour un script
cyano check --format sarif     # pour GitHub code scanning
```

Le niveau de chaque vérification (`error`, `warning`, `info` ou `off`) se règle dans [`cyanoplan.json`](/reference/configuration).

## La matrice de traçabilité

`cyano trace` reconstruit le tableau de `docs/99-tracabilite/matrice.md` à partir des fiches de cas d'utilisation (lignes Exigences, Règles, Entités, Écrans), des scénarios Gherkin et des opérations OpenAPI. Seul le bloc entre `<!-- cyanoplan:matrice:début -->` et `<!-- cyanoplan:matrice:fin -->` est réécrit : tes notes autour sont conservées.

```bash
cyano trace            # régénère la matrice
cyano trace --check    # échoue si elle n'est pas à jour (CI)
```

Le tableau ne se modifie jamais à la main : il se régénère après chaque modification de la conception.

## Ajouter un élément

`cyano add <type> "Titre"` écrit l'élément dans sa source de vérité avec l'identifiant libre suivant. Un identifiant déjà cité quelque part, même supprimé, n'est jamais réutilisé.

| Type | Fichier |
|---|---|
| `obj`, `exi`, `enf` | `docs/00-vision/vision.md` |
| `per` | `docs/00-vision/personas.md` |
| `evt` | `docs/01-domaine/evenements.md` |
| `rg` | `docs/02-regles-metier/regles.md` |
| `uc` | `docs/03-uml/cas-utilisation.md` (fiche) et `cas-utilisation.puml` |
| `ent` | `docs/03-uml/classes.puml` |
| `ecr` | `docs/07-ux-ui/parcours.md` |
| `adr` | nouveau fichier dans `docs/04-architecture/adr/`, à partir de `0000-modele.md` |

Seuls l'identifiant et le titre sont remplis ; le reste vaut `—` ou `à compléter`, pour que `check` continue de signaler ce qui manque. `--dry-run` montre ce qui serait ajouté sans rien écrire.
