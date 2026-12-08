# ADR-0005 — Habilitations et journal d'audit

- **Statut :** proposé
- **Date :** {{DATE}}
- **Décideurs :** à définir
- **Réf. :** ENF-003, ENF-005, ENF-006, RG-008, RG-009

## Contexte et problème

Les actions sur les commandes doivent être réservées aux rôles habilités (ENF-006, RG-008) et chaque changement de statut doit être conservé 5 ans dans un journal non modifiable (ENF-005, RG-009). Il faut choisir où vivent les identités et les rôles, et comment garantir que le journal n'est pas modifié.

## Critères de décision

- Intégration avec l'annuaire de l'entreprise (authentification unique).
- Contrôle d'accès vérifiable et testable (RG-008).
- Journal non modifiable, consultable par les auditeurs, conservé 5 ans.

## Options envisagées

1. Fournisseur d'identité de l'entreprise (OIDC ou SAML) et rôles portés par le jeton ; journal en base, en ajout seul.
2. Gestion des rôles dans l'application ; journal envoyé vers un service d'archivage externe.
3. Contrôle d'accès par attributs (ABAC) avec un moteur de politiques ; journal signé et chaîné.

## Décision

À prendre avec l'équipe sécurité.

## Conséquences

- ✅ Positives : à compléter après la décision.
- ⚠️ Négatives / compromis : à compléter après la décision.
- 🔁 Ce qu'il faudra réévaluer et quand : à chaque audit de conformité.
