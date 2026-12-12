# CLAUDE.md — Épicerie en ligne

@AGENTS.md

## Spécifique à Claude Code

- Les étapes de conception ont chacune une commande : `/cyano-vision`, `/cyano-domain`, `/cyano-rules`, `/cyano-uml`, `/cyano-architecture`, `/cyano-data-api`, `/cyano-ux`, `/cyano-review`.
- Avant toute implémentation, lancer `npx cyanoplan check` et corriger les erreurs signalées. Le skill `cyanoplan` (`.claude/skills/cyanoplan/`) décrit comment utiliser les outils du serveur MCP `cyanoplan`.
- Pour l'architecture, si le serveur MCP LikeC4 est configuré (`npx -y @likec4/mcp`), l'utiliser pour interroger le modèle plutôt que de relire le DSL brut.
- Pour l'UI haute fidélité, si le serveur MCP Figma est configuré, s'appuyer sur les composants et tokens Figma, et reporter les tokens dans `docs/07-ux-ui/tokens.json`.
- Quand une question de conception reste ouverte, l'ajouter à la section « Questions ouvertes » du fichier concerné plutôt que de deviner.
