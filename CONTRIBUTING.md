# Contribuer à Cyanoplan

Merci de ton intérêt ! Les contributions sont bienvenues : nouveaux templates, profils de projet, vérifications, traductions, corrections.

## Avant de commencer

- Pour un changement important, ouvre d'abord une issue pour en discuter.
- Respecte les principes du projet : tout est texte, traçabilité par identifiants (`OBJ`, `PER`, `EXI`, `ENF`, `RG`, `UC`, `ENT`, `EVT`, `ECR`, `ADR`), contenu généré en français et code en anglais, fonctionnement hors ligne, dépendances minimales.
- Toute nouvelle dépendance doit être justifiée par un ADR dans [`docs/adr/`](docs/adr/README.md).

## Mettre en place l'environnement

Il faut Rust 1.85 ou plus récent ([rustup](https://rustup.rs)).

```bash
cargo build
cargo run -- init /tmp/demo --name "Démo"
cargo run -- check /tmp/demo
```

## Avant d'ouvrir une pull request

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

- Chaque vérification de `src/checks/` a ses tests unitaires (un cas positif, un cas négatif au minimum).
- `tests/cli.rs` compare la sortie du binaire à `tests/golden/`. Ne modifie ces fichiers que si tu changes volontairement le comportement, et explique pourquoi dans la PR.
- Le texte affiché passe par `src/i18n/` : pas de chaîne affichée codée en dur dans les commandes.
- Modifier `template/` change ce que reçoivent tous les utilisateurs : respecte la syntaxe officielle de chaque langage (PlantUML, LikeC4, Context Mapper, Gherkin, DMN 1.3, BPMN 2.0, DBML, OpenAPI 3.1, AsyncAPI 3.0).
- Ajoute une ligne dans la section « Non publié » de [`CHANGELOG.md`](CHANGELOG.md).

## Organisation du code

| Dossier | Rôle |
|---|---|
| `src/cli/` | Commandes et affichage |
| `src/core/` | Chargement du projet, identifiants, utilitaires |
| `src/checks/` | Une vérification par fichier |
| `src/templates/` | Template intégré et initialisation |
| `src/i18n/` | Textes affichés (français, anglais à venir) |
| `template/` | Fichiers copiés dans les projets |

## Code de conduite

En participant, tu acceptes de respecter le [code de conduite](CODE_OF_CONDUCT.md).
