# ADR-0004 — JSON avec `serde_json`, YAML avec `serde_yaml_ng`

- **Statut :** accepté
- **Date :** 2026-12-08

## Contexte et problème

Cyanoplan lit `cyanoplan.json`, les JSON Schema et les design tokens, ainsi que les contrats OpenAPI et AsyncAPI en YAML. La Phase 2 en extraira les identifiants et les statuts.

## Options envisagées

- JSON : `serde_json` (référence de l'écosystème).
- YAML : `serde_yaml` (archivé par son auteur en 2024), `serde_yaml_ng` (suite maintenue, même API), `serde_norway`, `saphyr`.

## Décision

- **`serde_json`** avec la fonctionnalité `preserve_order`, pour conserver l'ordre des couches de `cyanoplan.json` dans les messages (comme la v0.1.0).
- **`serde_yaml_ng`** : même API que `serde_yaml`, maintenue. Branchée dès la Phase 1 dans `Project::read_yaml`, utilisée par les extracteurs de la Phase 2.

## Conséquences

- ✅ Formats lus avec des bibliothèques éprouvées, sans réseau.
- ⚠️ Les messages d'erreur JSON diffèrent de ceux de Node (« cyanoplan.json invalide : … »).
- 🔁 Réévaluer `saphyr` (YAML 1.2 complet, positions des nœuds) quand la Phase 2 aura besoin des numéros de ligne.
