# Avancement et validation

## L'avancement

```bash
cyano status
cyano status --format json
```

`status` affiche le statut de chaque couche (`draft`, `review`, `validated`), ses erreurs et avertissements, et la couverture de la conception :

```text
  Couverture :
    règles avec spécification exécutable   7/7
    cas d'utilisation avec comportement    4/4
    cas d'utilisation avec écran           4/4
    écrans avec wireframe                  5/5
    exigences non fonctionnelles avec ADR  4/4
```

## Valider une couche

`cyano validate <couche>` (`02`, `regles` ou `02-regles-metier`) suit l'ordre de conception :

- une couche avec des erreurs n'est jamais validée ;
- une couche avec des avertissements ne l'est qu'avec `--force` ;
- les couches précédentes doivent déjà être validées (`--force` pour passer outre) ;
- `--to review` ou `--to draft` change le statut sans condition.

Seule la valeur de la couche change dans `cyanoplan.json` : le reste du fichier est conservé tel quel.

::: warning Une décision humaine
Valider une couche engage l'équipe. Les agents IA sont instruits de ne jamais valider avec `--force` sans accord explicite, et le serveur MCP n'a pas d'outil de validation.
:::

## Modifier une couche validée

Une couche validée peut évoluer, mais elle doit repasser en revue : `cyano validate 02 --to review`, puis de nouveau `cyano validate 02`. [La garde](./garde) avec `--since` refuse une modification d'une couche validée qui n'est pas repassée par là.
