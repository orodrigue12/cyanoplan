# Décisions d'architecture du dépôt Cyanoplan

Ces ADR concernent l'outil Cyanoplan lui-même (et non les projets qu'il génère).
Chaque dépendance du binaire est justifiée ici.

| ADR | Décision | Statut |
|---|---|---|
| [ADR-0001](0001-rust.md) | Réécrire la CLI en Rust | accepté |
| [ADR-0002](0002-clap.md) | Analyse des arguments avec `clap` | accepté |
| [ADR-0003](0003-couleurs.md) | Couleurs avec `anstream` et `anstyle` | accepté |
| [ADR-0004](0004-json-yaml.md) | JSON avec `serde_json`, YAML avec `serde_yaml_ng` | accepté |
| [ADR-0005](0005-template-integre.md) | Template intégré au binaire avec `include_dir` | accepté |
| [ADR-0006](0006-regex-unicode.md) | `regex` et `unicode-normalization` pour l'analyse du texte | accepté |
| [ADR-0007](0007-tests-qualite.md) | Tests et qualité : `cargo test`, `tempfile`, rustfmt, clippy | accepté |
| [ADR-0008](0008-distribution.md) | Distribution : binaires, crates.io et paquet npm | accepté |
| [ADR-0009](0009-xml.md) | Lecture DMN et BPMN avec `quick-xml` | accepté |
| [ADR-0010](0010-questions-interactives.md) | Questions interactives de `init` avec `dialoguer` | accepté |
| [ADR-0011](0011-markdown.md) | Rendu HTML du Markdown avec `pulldown-cmark` | accepté |
| [ADR-0012](0012-mermaid-embarque.md) | Mermaid embarqué dans le binaire | accepté |
| [ADR-0013](0013-serveur-mcp.md) | Serveur MCP écrit sans SDK | accepté |
| [ADR-0014](0014-integration-editeurs.md) | Intégration aux éditeurs : serveur de langage dans le binaire, extension fine | accepté |
| [ADR-0015](0015-site-documentation.md) | Site de documentation avec VitePress | accepté |
