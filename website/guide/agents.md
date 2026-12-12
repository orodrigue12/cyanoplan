# Avec les agents IA

Cyanoplan est fait pour travailler avec des agents IA : ils rédigent la conception avec toi, la consultent avant de coder et la gardent à jour.

## Les instructions

`cyano init` installe les consignes de chaque agent :

| Fichier | Pour |
|---|---|
| `AGENTS.md` | Tous les agents (Codex, Copilot, Gemini…) : règle d'or, où trouver quoi, conventions, ordre de conception |
| `CLAUDE.md`, `.claude/commands/`, `.claude/skills/cyanoplan/` | Claude Code : les commandes `/cyano-…` et le skill qui explique les outils MCP |
| `.cursor/rules/cyanoplan.mdc` | Cursor |

## Le serveur MCP

`cyano mcp` est un serveur [MCP](https://modelcontextprotocol.io) sur stdio. Les projets créés par `init` le déclarent déjà dans `.mcp.json` (Claude Code) et `.cursor/mcp.json` (Cursor) :

```json
{
  "mcpServers": {
    "cyanoplan": { "command": "npx", "args": ["-y", "cyanoplan", "mcp"] }
  }
}
```

L'agent interroge alors la conception au lieu de relire tous les fichiers : « quelles règles concernent l'écran ECR-005 ? », « ajoute une règle pour le motif de refus ». Les outils sont décrits dans la [référence MCP](/reference/mcp).

Il n'y a pas d'outil pour valider une couche : c'est une décision humaine.

## Avant de rendre la main

Les consignes demandent à l'agent de lancer `cyano guard` avant de rendre la main. Avec le [hook git](./garde#en-hook-git), un commit qui casse la conception est refusé, que l'auteur soit un humain ou un agent.
