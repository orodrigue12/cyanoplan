# Matrice de traçabilité

> Mise à jour à chaque changement de conception. `npx cyanoplan check` signale les règles non reliées.

| Exigence | Cas d'utilisation | Règles | Entités | Écrans | API | Tests (à venir) |
|---|---|---|---|---|---|---|
| EXI-001 Passer une commande | UC-001 | RG-001, RG-002, RG-007 | ENT-001, ENT-003 | ECR-001, ECR-002 | `submitOrder` | `commande.feature` @RG-001, @RG-002 |
| EXI-002 Traiter une commande | UC-002 | RG-003, RG-004, RG-005 | ENT-001 | ECR-004, ECR-005 | `acceptOrder`, `rejectOrder` | `commande.feature` @RG-003, @RG-004 |
| EXI-003 Suivre une commande | UC-003 | — | ENT-001 | ECR-003 | `getOrder` | |
| — (automatique) | UC-004 | RG-006 | ENT-001 | — | — | `commande.feature` @RG-006 |
