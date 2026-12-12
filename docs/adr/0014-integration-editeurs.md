# ADR-0014 — Intégration aux éditeurs : serveur de langage dans le binaire, extension fine

- **Statut :** accepté
- **Date :** 2026-12-12

## Contexte et problème

La v0.7.0 amène Cyanoplan dans VS Code et Cursor : problèmes en direct, survol, navigation et complétion des identifiants, vue des couches, commandes. Toute la connaissance de la conception (lecteurs par format, graphe, vérifications) est déjà dans le binaire Rust. La refaire en TypeScript créerait deux implémentations qui divergeraient.

## Options envisagées

1. **Extension en TypeScript qui appelle `cyanoplan check --format json`** à chaque enregistrement : simple, mais pas de survol, de définition ni de complétion, et rien sur un fichier non enregistré.
2. **Serveur de langage (LSP) dans le binaire**, et une extension qui n'est qu'un client : la même intelligence sert VS Code, Cursor, Neovim, Zed, Helix et JetBrains.
   - 2a. Avec les crates `lsp-server` et `lsp-types` : types complets, mais plusieurs dépendances (dont `url` et `crossbeam-channel`).
   - 2b. Écrit à la main avec `serde_json`, comme le serveur MCP (ADR-0013) : seules les quelques requêtes utiles sont nécessaires.

## Décision

Option 2b : **`cyanoplan lsp`**, écrit sans nouvelle dépendance Rust dans `src/lsp/`.

- Messages JSON-RPC avec en-tête `Content-Length` ; documents synchronisés en entier, ce qui suffit pour des fichiers de conception.
- Le serveur travaille sur les textes que tient l'éditeur, enregistrés ou non (`Project::set_text`), et republie les diagnostics de tous les fichiers à chaque changement.
- Positions en UTF-16 (ou UTF-8 si l'éditeur le propose).
- Requêtes : `hover`, `definition`, `references`, `completion` ; requête propre `cyanoplan/design` (couches et éléments, pour la vue latérale) et notification `cyanoplan/changed` (totaux, pour la barre d'état).

L'extension (`editors/vscode/`) est en TypeScript, avec une seule dépendance d'exécution : **`vscode-languageclient`** (Microsoft), le client LSP de référence. Elle est empaquetée par `esbuild` en un seul fichier. Ses commandes appellent le binaire.

## Conséquences

- ✅ Une seule implémentation de la conception, testée en Rust.
- ✅ Les autres éditeurs LSP n'ont besoin que d'une ligne de configuration.
- ✅ Les tests de l'extension tournent dans un vrai éditeur (`npm test`), avec un profil jetable.
- ⚠️ L'extension a besoin du binaire : réglage `cyanoplan.path` ou `PATH` pour l'instant ; des versions de l'extension par plateforme, avec le binaire, viendront en v1.0.
- ⚠️ Le protocole LSP est suivi à la main pour les requêtes utilisées.
