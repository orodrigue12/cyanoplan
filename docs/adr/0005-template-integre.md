# ADR-0005 — Template intégré au binaire avec `include_dir`

- **Statut :** accepté
- **Date :** 2026-12-08

## Contexte et problème

`init` copie le dossier `template/`. Un binaire distribué seul doit contenir ces fichiers, sans les télécharger (principe « hors ligne par défaut »).

## Options envisagées

1. `include_dir` : intègre un dossier entier à la compilation.
2. `rust-embed` : même but, plus de fonctionnalités (compression, rechargement en développement).
3. Un script `build.rs` maison.

## Décision

Option retenue : **`include_dir`**, la plus simple. Les fichiers cachés (`.claude/`, `.cursor/`, `.mcp.json`, `.vscode/`) sont inclus ; l'ordre de copie est trié par nom.

## Conséquences

- ✅ `init` fonctionne partout, hors ligne, avec un fichier unique.
- ⚠️ Toute modification de `template/` demande une recompilation.
- 🔁 Phase 3 : les profils (`templates/profiles/`) utiliseront le même mécanisme.
