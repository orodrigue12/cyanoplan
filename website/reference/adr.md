# Décisions d'architecture (ADR)

Les choix techniques de Cyanoplan sont tracés comme ceux d'un projet conçu avec Cyanoplan : un ADR par décision, dans [`docs/adr/`](https://github.com/orodrigue12/cyanoplan/tree/main/docs/adr) du dépôt.

| Décision | Titre | Statut |
|---|---|---|
| [ADR-0001](https://github.com/orodrigue12/cyanoplan/blob/main/docs/adr/0001-rust.md) | Réécrire la CLI en Rust | accepté |
| [ADR-0002](https://github.com/orodrigue12/cyanoplan/blob/main/docs/adr/0002-clap.md) | Analyse des arguments avec `clap` | accepté |
| [ADR-0003](https://github.com/orodrigue12/cyanoplan/blob/main/docs/adr/0003-couleurs.md) | Couleurs avec `anstream` et `anstyle` | accepté |
| [ADR-0004](https://github.com/orodrigue12/cyanoplan/blob/main/docs/adr/0004-json-yaml.md) | JSON avec `serde_json`, YAML avec `serde_yaml_ng` | accepté |
| [ADR-0005](https://github.com/orodrigue12/cyanoplan/blob/main/docs/adr/0005-template-integre.md) | Template intégré au binaire avec `include_dir` | accepté |
| [ADR-0006](https://github.com/orodrigue12/cyanoplan/blob/main/docs/adr/0006-regex-unicode.md) | `regex` et `unicode-normalization` pour l'analyse du texte | accepté |
| [ADR-0007](https://github.com/orodrigue12/cyanoplan/blob/main/docs/adr/0007-tests-qualite.md) | Tests et qualité : `cargo test`, `tempfile`, rustfmt, clippy | accepté |
| [ADR-0008](https://github.com/orodrigue12/cyanoplan/blob/main/docs/adr/0008-distribution.md) | Distribution : binaires, crates.io et paquet npm | accepté |
| [ADR-0009](https://github.com/orodrigue12/cyanoplan/blob/main/docs/adr/0009-xml.md) | Lecture DMN et BPMN avec `quick-xml` | accepté |
| [ADR-0010](https://github.com/orodrigue12/cyanoplan/blob/main/docs/adr/0010-questions-interactives.md) | Questions interactives de `init` avec `dialoguer` | accepté |
| [ADR-0011](https://github.com/orodrigue12/cyanoplan/blob/main/docs/adr/0011-markdown.md) | Rendu HTML du Markdown avec `pulldown-cmark` | accepté |
| [ADR-0012](https://github.com/orodrigue12/cyanoplan/blob/main/docs/adr/0012-mermaid-embarque.md) | Mermaid embarqué dans le binaire | accepté |
| [ADR-0013](https://github.com/orodrigue12/cyanoplan/blob/main/docs/adr/0013-serveur-mcp.md) | Serveur MCP écrit sans SDK | accepté |
| [ADR-0014](https://github.com/orodrigue12/cyanoplan/blob/main/docs/adr/0014-integration-editeurs.md) | Intégration aux éditeurs : serveur de langage dans le binaire, extension fine | accepté |
