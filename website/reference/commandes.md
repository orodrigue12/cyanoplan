<!-- Page générée à partir de l'aide intégrée (UPDATE_GOLDEN=1 cargo test --test cli). Ne pas modifier à la main. -->

# Commandes

Chaque commande s'écrit `cyanoplan` ou, en plus court, `cyano`. Cette page reprend l'aide intégrée : `cyano <commande> --help` affiche le même texte dans le terminal.

## init

```text
cyanoplan init [dossier] [--name "Nom"] [--profile PROFIL] [--force] [--yes]

Crée la structure de conception dans le dossier (par défaut : le dossier courant) :
docs/, cyanoplan.json, instructions des agents (AGENTS.md, CLAUDE.md, .cursor/, .claude/)
et serveurs MCP. Les fichiers déjà présents sont conservés.

Options :
  --name "Nom"        Nom du projet, repris dans les fichiers.
  --profile PROFIL    web (défaut), mobile, api, saas ou entreprise.
  --force             Remplace les fichiers déjà présents.
  -y, --yes           Ne pose aucune question : valeurs par défaut.

Sans --name ni --profile, dans un terminal, les questions sont posées une à une.

Codes de sortie : 0 si la structure est créée, 1 sinon.

Exemples :
  cyanoplan init mon-projet --name "Mon Projet" --profile api
  cyanoplan init . --yes
```

## check

```text
cyanoplan check [dossier] [--format text|json|sarif]

Vérifie la complétude et la traçabilité de la conception : fichiers requis, identifiants
en double ou inconnus, règles sans scénario, cas d'utilisation sans comportement ni écran,
termes interdits du glossaire, exigences sans ADR, matrice à jour…
Le niveau de chaque vérification se règle dans cyanoplan.json ("checks").

Options :
  --format text       Rapport lisible (défaut).
  --format json       Rapport JSON, pour les scripts.
  --format sarif      Rapport SARIF 2.1.0, pour GitHub code scanning.

Codes de sortie : 0 sans erreur (les avertissements n'échouent pas), 1 s'il reste une erreur.

Exemples :
  cyanoplan check
  cyanoplan check ../mon-projet --format json
```

## trace

```text
cyanoplan trace [dossier] [--check]

Régénère le tableau de docs/99-tracabilite/matrice.md à partir des fiches de cas
d'utilisation, des scénarios Gherkin et des opérations OpenAPI. Seul le bloc entre les
marqueurs cyanoplan:matrice est réécrit : les notes autour sont conservées.

Options :
  --check             N'écrit rien : vérifie seulement que la matrice est à jour.

Codes de sortie : 0 si la matrice est écrite ou à jour, 1 si elle ne l'est pas (--check)
ou si l'écriture échoue.

Exemples :
  cyanoplan trace
  cyanoplan trace --check
```

## graph

```text
cyanoplan graph [dossier] [--format mermaid|json] [-o fichier]

Exporte le graphe de traçabilité : chaque élément et les liens entre eux.

Options :
  --format mermaid    Diagramme Mermaid (défaut).
  --format json       Nœuds et liens en JSON.
  -o, --output F      Écrit dans le fichier F au lieu de la sortie standard.

Codes de sortie : 0 si le graphe est exporté, 1 sinon.

Exemples :
  cyanoplan graph > graphe.mmd
  cyanoplan graph --format json -o graphe.json
```

## export

```text
cyanoplan export [dossier] [-o dossier-du-site] [--pdf[=fichier]] [--plantuml-server URL]

Génère le site statique de la conception, lisible hors ligne (ouvre index.html) :
avancement, une page par fichier et par élément, graphe, vérifications, recherche.
Les diagrammes Mermaid sont dessinés sans réseau ; PlantUML l'est si plantuml est
installé (plantuml dans le PATH, CYANOPLAN_PLANTUML ou PLANTUML_JAR).

Options :
  -o, --output D          Dossier du site (défaut : site/ dans le projet).
  --pdf[=F]               Écrit aussi conception.html (toute la conception, imprimable) et
                          la convertit en PDF avec Chrome, Chromium ou Edge
                          (CYANOPLAN_BROWSER pour en choisir un).
  --plantuml-server URL   Dessine PlantUML avec ce serveur (le texte des diagrammes lui est envoyé).

Codes de sortie : 0 si le site (et le PDF demandé) est écrit, 1 sinon.

Exemples :
  cyanoplan export
  cyanoplan export --pdf=conception.pdf
```

## serve

```text
cyanoplan serve [dossier] [-p port] [--open] [--plantuml-server URL]

Sert le site de la conception sur 127.0.0.1 et recharge la page à chaque modification
de docs/ ou de cyanoplan.json. Ctrl+C pour arrêter.

Options :
  -p, --port N            Port (4000 par défaut ; 0 : un port libre).
  --open                  Ouvre le navigateur.
  --plantuml-server URL   Dessine PlantUML avec ce serveur.

Codes de sortie : 1 si le serveur ne peut pas démarrer.

Exemples :
  cyanoplan serve --open
  cyanoplan serve ../mon-projet -p 8080
```

## add

```text
cyanoplan add <type> "Titre" [dossier] [--dry-run]

Ajoute un élément dans sa source de vérité avec l'identifiant libre suivant. Un identifiant
déjà cité, même supprimé, n'est jamais réutilisé. Seuls l'identifiant et le titre sont
remplis : complète le reste, puis lance trace et check.

Types :
  obj, exi, enf       docs/00-vision/vision.md
  per                 docs/00-vision/personas.md
  evt                 docs/01-domaine/evenements.md
  rg                  docs/02-regles-metier/regles.md
  uc                  docs/03-uml/cas-utilisation.md et cas-utilisation.puml
  ent                 docs/03-uml/classes.puml
  ecr                 docs/07-ux-ui/parcours.md
  adr                 nouveau fichier dans docs/04-architecture/adr/

Options :
  --dry-run           Montre l'ajout sans rien écrire.

Codes de sortie : 0 si l'élément est ajouté, 1 sinon.

Exemples :
  cyanoplan add rg "Une commande annulée n'est plus modifiable"
  cyanoplan add uc "Annuler une commande" --dry-run
```

## status

```text
cyanoplan status [dossier] [--format text|json]

Affiche le statut de chaque couche (draft, review, validated), ses éléments, ses erreurs
et avertissements, la couverture de la conception et la prochaine couche à valider.

Options :
  --format json       Le même rapport en JSON.

Codes de sortie : 0, ou 1 si le dossier n'est pas un projet Cyanoplan.

Exemples :
  cyanoplan status
  cyanoplan status --format json
```

## validate

```text
cyanoplan validate <couche> [dossier] [--to draft|review|validated] [--force]

Change le statut d'une couche dans cyanoplan.json, dans l'ordre de conception. La couche
se désigne par son numéro (02), son nom (regles) ou son dossier (02-regles-metier).
Valider est une décision humaine : les agents IA ne doivent pas le faire seuls.

Règles :
  - une couche avec des erreurs n'est jamais validée ;
  - une couche avec des avertissements ne l'est qu'avec --force ;
  - les couches précédentes doivent déjà être validées (--force pour passer outre) ;
  - --to review et --to draft changent le statut sans condition.

Codes de sortie : 0 si le statut change, 1 sinon.

Exemples :
  cyanoplan validate 00
  cyanoplan validate 02 --to review
```

## guard

```text
cyanoplan guard [dossier] [--since REF] [--install-hook [--force]]

La garde avant le code. Elle échoue si :
  - la conception a des erreurs ;
  - la matrice de traçabilité n'est pas à jour ;
  - avec --since, un fichier d'une couche validée a changé depuis la référence git REF
    sans que la couche soit repassée en revue.

Options :
  --since REF         Référence git de comparaison (main, HEAD, un commit…).
  --install-hook      Installe la garde en hook git pre-commit (--since HEAD).
  --force             Avec --install-hook, remplace un autre hook pre-commit.

Codes de sortie : 0 si la garde passe, 1 sinon.

Exemples :
  cyanoplan guard --since main
  cyanoplan guard --install-hook
```

## mcp

```text
cyanoplan mcp [dossier]

Serveur MCP (Model Context Protocol) sur l'entrée et la sortie standard, pour les agents
IA (Claude Code, Cursor…). Il est lancé par l'agent, pas à la main : les projets créés par
init le déclarent dans .mcp.json et .cursor/mcp.json.

Outils : check, status, get_element, search, neighbourhood, trace, add.
Ressources : les fichiers de docs/ et cyanoplan.json.
Valider une couche n'est pas un outil : c'est une décision humaine.

Exemple de déclaration (.mcp.json) :
  { "mcpServers": { "cyanoplan": { "command": "cyanoplan", "args": ["mcp"] } } }
```

## lsp

```text
cyanoplan lsp [--stdio]

Serveur de langage (Language Server Protocol) sur l'entrée et la sortie standard, pour les
éditeurs : VS Code et Cursor (extension Cyanoplan), Neovim, Zed, Helix, JetBrains…
Il est lancé par l'éditeur, pas à la main. Il trouve le projet (dossier qui contient
cyanoplan.json) dans les dossiers ouverts, ou au-dessus du premier fichier ouvert.

Ce qu'il apporte :
  - les erreurs et avertissements de check, en direct, même sur un fichier non enregistré ;
  - au survol d'un identifiant : son type, son titre, sa définition et ses citations ;
  - aller à la définition (F12) et lister les citations (Maj+F12) ;
  - la complétion des identifiants après RG-, UC-, ENT-…

Exemple (Neovim) :
  vim.lsp.start({ name = "cyanoplan", cmd = { "cyanoplan", "lsp" } })
```
