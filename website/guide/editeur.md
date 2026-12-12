# Dans l'éditeur

## L'extension VS Code / Cursor

L'extension **Cyanoplan** apporte la conception dans l'éditeur :

- les **problèmes** de `check` en direct, sur la bonne ligne, même avant d'enregistrer ;
- le **survol** d'un identifiant : type, titre, fichier de définition et nombre de citations ;
- **aller à la définition** (F12) et **lister les citations** (Maj+F12) ;
- la **complétion** des identifiants après `RG-`, `UC-`… ;
- une vue **Conception** dans l'explorateur : les couches, leur statut, leurs problèmes et leurs éléments ;
- le nombre d'erreurs et d'avertissements dans la **barre d'état** ;
- les commandes dans la palette (« Cyanoplan : … ») : initialiser, ajouter un élément, vérifier, régénérer la matrice, garde, avancement, export, aperçu du site dans l'éditeur.

Installe-la depuis le Marketplace de VS Code ou depuis Open VSX (Cursor, VSCodium) en cherchant « Cyanoplan ». Elle s'active dans tout dossier qui contient un `cyanoplan.json`, et les projets créés par `init` la recommandent.

L'extension contient le binaire de ta plateforme. Pour en utiliser un autre, règle `cyanoplan.path`.

## Les autres éditeurs

L'intelligence de l'extension vient de `cyano lsp`, un serveur de langage ([LSP](https://microsoft.github.io/language-server-protocol/)) intégré au binaire. Tout éditeur qui parle LSP peut s'en servir.

::: code-group

```lua [Neovim]
vim.lsp.start({
  name = "cyanoplan",
  cmd = { "cyanoplan", "lsp" },
  root_dir = vim.fs.root(0, "cyanoplan.json"),
})
```

```toml [Helix (languages.toml)]
[language-server.cyanoplan]
command = "cyanoplan"
args = ["lsp"]

[[language]]
name = "markdown"
language-servers = ["marksman", "cyanoplan"]
```

```json [Zed (settings.json)]
{
  "lsp": {
    "cyanoplan": { "binary": { "path": "cyanoplan", "arguments": ["lsp"] } }
  },
  "languages": {
    "Markdown": { "language_servers": ["cyanoplan", "..."] }
  }
}
```

:::

Le serveur cherche le `cyanoplan.json` dans le dossier ouvert (ou jusqu'à deux niveaux en dessous), sinon au-dessus du premier fichier ouvert.

## Extensions complémentaires

Pour éditer chaque format, les projets créés par `init` recommandent aussi :

| Extension | Usage |
|---|---|
| PlantUML (`jebbs.plantuml`) | Aperçu des diagrammes UML et wireframes Salt |
| Markdown Preview Mermaid (`bierner.markdown-mermaid`) | Diagrammes Mermaid dans l'aperçu Markdown |
| LikeC4 (`likec4.likec4-vscode`) | Architecture C4 avec aperçu live |
| Context Mapper (`contextmapper.context-mapper-vscode-extension`) | Modélisation DDD |
| Cucumber (`CucumberOpen.cucumber-official`) | Coloration et validation Gherkin |
| BPMN/DMN Editor (`kie-group.vscode-extension-kie-editors`) | Processus et tables de décision |
| Draw.io Integration (`hediet.vscode-drawio`) | Schémas libres et flows |
| Excalidraw (`pomdtr.excalidraw-editor`) | Esquisses, event storming |
| DBML (`matt-meyers.vscode-dbml`) | Modèle de données |
| OpenAPI (`42Crunch.vscode-openapi`) | Contrats d'API |
| YAML (`redhat.vscode-yaml`) | Validation des fichiers YAML |
