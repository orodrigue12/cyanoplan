# Cyanoplan pour VS Code et Cursor

La conception logicielle [Cyanoplan](https://github.com/orodrigue12/cyanoplan) dans l'éditeur. L'extension s'active dans tout dossier qui contient un `cyanoplan.json`.

## Ce qu'elle apporte

- **Problèmes en direct** : les erreurs et avertissements de `cyanoplan check` dans l'onglet Problèmes, à chaque frappe, même avant d'enregistrer.
- **Survol** d'un identifiant (`RG-003`, `UC-001`…) : son type, son titre, son fichier de définition et le nombre de citations.
- **Navigation** : F12 va à la définition, Maj+F12 liste toutes les citations.
- **Complétion** des identifiants existants après `RG-`, `UC-`, `ENT-`…
- **Vue « Conception »** dans l'explorateur : les couches avec leur statut (brouillon, en revue, validée), leurs problèmes et leurs éléments. Un clic ouvre la définition.
- **Barre d'état** : nombre d'erreurs et d'avertissements ; un clic ouvre l'onglet Problèmes.
- **Commandes** (palette, préfixe « Cyanoplan ») : initialiser une conception, ajouter un élément, vérifier, régénérer la matrice, garde avant le code, avancement des couches, exporter le site, aperçu du site dans l'éditeur.

## Prérequis

Le binaire `cyanoplan` (version 0.7 ou plus récente) doit être installé : dans le `PATH`, ou indiqué par le réglage `cyanoplan.path`. L'extension lance `cyanoplan lsp` ; tout le travail est fait par le binaire, hors ligne.

## Installation

En attendant la publication sur le Marketplace et sur Open VSX, installe le paquet `.vsix` : palette → « Extensions : Installer à partir d'un VSIX… ». Il fonctionne dans VS Code et dans Cursor.

## Développement

```bash
npm install
npm run typecheck && npm run lint
npm test        # lance l'extension dans VS Code ou Cursor sur un projet neuf
npm run package # produit cyanoplan-<version>.vsix
```
