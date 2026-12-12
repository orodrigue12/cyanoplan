# ADR-0013 — Serveur MCP écrit sans SDK

- **Statut :** accepté
- **Date :** 2026-12-08

## Contexte et problème

Depuis la v0.6.0, `cyanoplan mcp` expose la conception aux agents IA (Claude Code, Cursor…) par le Model Context Protocol : des outils (`check`, `status`, `get_element`, `search`, `neighbourhood`, `trace`, `add`) et les fichiers de `docs/` comme ressources. Le serveur ne parle que sur stdio : des messages JSON-RPC, un par ligne.

La version actuelle du protocole, 2026-07-28, est sans état : chaque requête porte sa version dans `params._meta`, et `server/discover` décrit le serveur. Les clients plus anciens (2024-11-05 à 2025-11-25) commencent par `initialize`.

## Options envisagées

1. **SDK officiel `rmcp`** : suit le protocole de près, mais tire `tokio`, `futures`, `schemars` et des dizaines de crates, pour un binaire qui n'a besoin ni d'asynchrone ni de réseau.
2. **Implémentation à la main avec `serde_json`**, déjà utilisé : la partie stdio du protocole se limite à lire une ligne, répondre une ligne.

## Décision

Option 2 : `src/mcp/` implémente le serveur sans nouvelle dépendance.

- Une requête qui porte `io.modelcontextprotocol/protocolVersion` = `2026-07-28` est servie sans état. Une autre version reçoit l'erreur `-32022` avec la liste des versions acceptées ; une requête sans version reçoit `-32602`.
- `initialize` choisit le mode des versions précédentes pour la durée du processus : la version demandée si elle est connue, sinon 2025-11-25. `ping` et `notifications/initialized` sont alors acceptés.
- Rien d'autre que des messages JSON-RPC n'est écrit sur stdout : ni bannière ni couleur. Les erreurs du processus vont sur stderr.
- Les ressources ont des URI `cyanoplan:///docs/...`. Seuls les fichiers que liste `resources/list` sont lisibles : aucun chemin venu du client n'atteint le disque.
- Valider une couche n'est pas un outil : c'est une décision humaine.

## Conséquences

- ✅ Aucune dépendance de plus, binaire inchangé en taille.
- ✅ Compatible avec les clients actuels et anciens.
- ⚠️ Chaque nouvelle version du protocole (mars et septembre) est à suivre à la main ; les tests de `src/mcp/` décrivent le comportement attendu.
- ⚠️ Pas de transport HTTP : il n'est pas nécessaire pour un outil local.
