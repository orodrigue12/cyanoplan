<!-- Page générée à partir de l'aide intégrée (UPDATE_GOLDEN=1 cargo test --test cli). Ne pas modifier à la main. -->

# Vérifications

`cyano check` lit tous les fichiers de `docs/`, construit le graphe de traçabilité puis applique ces vérifications. Le niveau de chacune se règle dans `cyanoplan.json` : voir [Configuration](./configuration).

::: v-pre
| Vérification | Niveau par défaut | Ce qui est vérifié |
|---|---|---|
| `required-files` | erreur | Les fichiers obligatoires de la conception existent. |
| `template-vars` | erreur | Aucune variable de template {{…}} ne reste dans docs/. |
| `duplicate-id` | erreur | Chaque identifiant est défini une seule fois. |
| `unknown-reference` | erreur | Chaque identifiant cité est défini dans sa source de vérité. |
| `rule-without-spec` | avertissement | Chaque règle RG a une spécification exécutable (Gherkin ou DMN). |
| `usecase-without-sheet` | avertissement | Chaque cas d'utilisation du diagramme a une fiche. |
| `usecase-without-behavior` | avertissement | Chaque cas d'utilisation a un diagramme de séquence ou d'activité. |
| `usecase-without-screen` | avertissement | Chaque cas d'utilisation est relié à au moins un écran. |
| `event-not-modeled` | avertissement | Chaque événement EVT figure dans le CML et dans AsyncAPI. |
| `status-mismatch` | avertissement | Les statuts sont identiques en CML, UML, DBML, JSON Schema et OpenAPI. |
| `forbidden-term` | avertissement | Les synonymes interdits du glossaire ne sont pas utilisés. |
| `enf-without-adr` | avertissement | Chaque exigence non fonctionnelle ENF est couverte par un ADR. |
| `not-in-matrix` | avertissement | Chaque règle et chaque cas d'utilisation figurent dans la matrice. |
| `matrix-outdated` | avertissement | La matrice de traçabilité est à jour (cyanoplan trace). |
| `screen-without-wireframe` | info | Chaque écran ECR a un wireframe. |
| `open-questions` | info | Questions ouvertes restant à résoudre. |
| `layer-status` | info | Couches de conception pas encore validées. |
| `config` | erreur | cyanoplan.json est valide. |
:::

`check` sort avec le code 1 dès qu'il reste une erreur ; les avertissements et les informations ne le font pas échouer.
