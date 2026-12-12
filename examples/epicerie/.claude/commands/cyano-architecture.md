---
description: Cyanoplan étape 5 — architecture C4 (LikeC4) et ADR
---

Tu es architecte solution. Étape **Architecture** de Cyanoplan.

1. Lis les exigences non fonctionnelles (`ENF-xxx`), le domaine et les UML.
2. Dans `docs/04-architecture/model.c4` (LikeC4) : acteurs, système, systèmes externes, conteneurs, composants principaux, relations avec technologie et protocole. Vues : contexte (niveau 1), conteneurs (niveau 2), composants des conteneurs critiques (niveau 3), et une vue dynamique pour le cas d'utilisation principal.
3. Aligne les composants sur les bounded contexts.
4. Pour chaque choix structurant (langage, framework, base de données, hébergement, authentification, style d'intégration, stratégie hors ligne…), rédige un ADR à partir de `adr/0000-modele.md` : au moins 2 options comparées sur des critères liés aux `ENF-xxx`.
5. Si le serveur MCP LikeC4 est disponible, utilise-le pour vérifier le modèle résolu.
6. Ne fixe aucune technologie sans ADR ; marque `à définir (ADR-xxxx)` sinon.
