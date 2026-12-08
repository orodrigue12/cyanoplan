# ADR-0012 — Mermaid embarqué dans le binaire

- **Statut :** accepté
- **Date :** 2026-12-08

## Contexte et problème

Le site produit par `cyanoplan export` montre des diagrammes Mermaid : les blocs `mermaid` des fichiers Markdown, le graphe de traçabilité et le voisinage de chaque élément. Cyanoplan fonctionne hors ligne par défaut. Mermaid est une bibliothèque JavaScript : soit le site la charge depuis un CDN, soit elle est livrée avec lui. Aucun moteur de rendu Mermaid n'existe en Rust.

## Options envisagées

1. **Charger Mermaid depuis un CDN** : binaire léger, mais un site qui ne s'affiche pas hors ligne, une requête vers un tiers à chaque ouverture et une version qui peut changer sous nos pieds.
2. **Embarquer `mermaid.min.js` dans le binaire** et le copier dans chaque site : tout fonctionne depuis `file://`, sans réseau.
3. **Laisser les diagrammes en texte** : aucun coût, mais le site perd une grande partie de son intérêt.

## Décision

Option 2 : **Mermaid 12.4.1** est rangé dans `assets/vendor/mermaid/` (fichier `mermaid.min.js`, licence MIT dans `LICENSE`, version dans `VERSION`) et intégré au binaire avec `include_bytes!`.

- Le fichier vient de l'archive npm officielle `mermaid-12.4.1.tgz`. Son intégrité a été vérifiée avec la somme sha512 publiée par le registre : `8uCLCSeow+N6CrNzAB54lbNFipC1DOPXZeOTeSlfvJaNUohg0A9eebmJNxs4Ik/OyEDqmF2thvyCzkwkmNnTtg==`.
- Le site copie `mermaid.min.js` et sa licence (`mermaid.LICENSE.txt`). Seules les pages qui contiennent un diagramme le chargent.
- Mettre à jour Mermaid se fait par une PR qui remplace les trois fichiers, avec la nouvelle somme dans cet ADR.
- `.gitattributes` marque le dossier comme code tiers (`linguist-vendored -diff`).

## Conséquences

- ✅ Site complet hors ligne, sans requête vers un tiers.
- ✅ Version figée et vérifiée.
- ⚠️ Le binaire grossit d'environ 5,7 Mo (et non 3 Mo comme estimé au départ), et chaque site exporté aussi.
- ⚠️ Les failles de sécurité de Mermaid nous concernent : il faut suivre ses versions.
