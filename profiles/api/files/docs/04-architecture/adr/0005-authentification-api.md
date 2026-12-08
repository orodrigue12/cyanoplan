# ADR-0005 — Authentification des applications clientes

- **Statut :** proposé
- **Date :** {{DATE}}
- **Décideurs :** à définir
- **Réf. :** ENF-003, ENF-005, UC-001, UC-002, UC-003

## Contexte et problème

Chaque appel à l'API doit être authentifié (ENF-005) et les données personnelles protégées en transit (ENF-003). Le contrat `openapi.yaml` déclare un schéma `bearerAuth` ; reste à choisir qui émet les jetons et comment ils sont vérifiés.

## Critères de décision

- Sécurité : durée de vie courte, révocation possible.
- Simplicité d'intégration pour les applications clientes.
- Pas de dépendance forte à un fournisseur.

## Options envisagées

1. OAuth 2.0 avec un serveur d'autorisation existant (flux « client credentials » et « authorization code »).
2. Jetons JWT émis par l'API elle-même.
3. Clés d'API statiques par application cliente.

## Décision

À prendre. Les clés statiques (option 3) sont écartées pour les appels faits au nom d'un client.

## Conséquences

- ✅ Positives : à compléter après la décision.
- ⚠️ Négatives / compromis : à compléter après la décision.
- 🔁 Ce qu'il faudra réévaluer et quand : à l'ouverture de l'API à des partenaires externes.
