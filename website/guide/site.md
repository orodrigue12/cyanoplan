# Le site de la conception

## Exporter

```bash
cyano export                    # site statique dans site/
cyano export --output public    # ailleurs
cyano export --pdf              # en plus, toute la conception en PDF
```

Le site s'ouvre hors ligne, même par un double-clic sur `index.html` :

- l'accueil montre l'avancement de chaque couche et la couverture ;
- chaque fichier de `docs/` a sa page : Markdown rendu, scénarios Gherkin colorés, tables de décision DMN, étapes BPMN, opérations OpenAPI, canaux AsyncAPI, nuancier des design tokens ;
- chaque identifiant est un lien vers la page de son élément, qui montre où il est défini, ce qu'il relie, ce qui le cite et son voisinage en diagramme ;
- la recherche (touche `/`) trouve un élément par identifiant ou par titre.

La [démo](/exemple) est le site de l'exemple complet.

## Les diagrammes

Les diagrammes **Mermaid** sont dessinés sans réseau : Mermaid est intégré au binaire.

Les diagrammes **PlantUML** sont dessinés si PlantUML est installé : `plantuml` dans le PATH, ou `CYANOPLAN_PLANTUML`, ou `PLANTUML_JAR` avec Java. Sinon leur source est affichée. Pour utiliser un serveur PlantUML, choisis-le explicitement ; le texte des diagrammes lui est alors envoyé :

```bash
cyano export --plantuml-server https://www.plantuml.com/plantuml
```

## Le PDF

`cyano export --pdf` écrit `site/conception.html`, toute la conception sur une page imprimable, et la convertit en `site/conception.pdf` avec Chrome, Chromium ou Edge s'il est installé (`CYANOPLAN_BROWSER=/chemin/du/navigateur` pour en choisir un). Sans navigateur, ouvre `conception.html` et imprime-la en PDF.

## L'aperçu en direct

```bash
cyano serve            # http://127.0.0.1:4000
cyano serve --open     # et l'ouvre dans le navigateur
cyano serve --port 0   # sur un port libre
```

La page se recharge à chaque modification de `docs/`. Le serveur n'écoute que sur 127.0.0.1. Ajoute `site/` à ton `.gitignore` si tu ne veux pas versionner le site.
