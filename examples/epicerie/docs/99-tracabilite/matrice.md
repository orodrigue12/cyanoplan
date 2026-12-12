# Matrice de traçabilité

> Le tableau est généré par `npx cyanoplan trace` à partir des fichiers de conception : ne le modifie pas à la main.
> `npx cyanoplan check` signale une matrice qui n'est plus à jour.

<!-- cyanoplan:matrice:début -->
| Exigence | Cas d'utilisation | Règles | Entités | Écrans | API | Tests |
|---|---|---|---|---|---|---|
| EXI-001 Passer une commande depuis un catalogue | UC-001 | RG-001, RG-002, RG-007 | ENT-001, ENT-003 | ECR-001, ECR-002 | `submitOrder` | `commande.feature` @RG-001, @RG-002 |
| EXI-002 Valider ou refuser une commande (commerçant) | UC-002 | RG-003, RG-004, RG-005 | ENT-001 | ECR-004, ECR-005 | `acceptOrder`, `rejectOrder` | `commande.feature` @RG-003, @RG-004, @RG-005 |
| EXI-003 Suivre le statut d'une commande (client) | UC-003 | — | ENT-001 | ECR-003 | `getOrder` | — |
| — (traitement automatique) | UC-004 | RG-006 | ENT-001 | — | — | `commande.feature` @RG-006 |
<!-- cyanoplan:matrice:fin -->

## Notes manuelles

<!-- Cette section est conservée telle quelle par `cyanoplan trace`. -->
