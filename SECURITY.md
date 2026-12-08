# Politique de sécurité

## Versions prises en charge

Seule la dernière version publiée reçoit des correctifs de sécurité.

## Signaler une vulnérabilité

Ne signale pas une vulnérabilité dans une issue publique.

Utilise le signalement privé de GitHub : onglet **Security** du dépôt, puis **Report a vulnerability**. Indique la version concernée, les étapes pour reproduire et l'impact possible.

Tu recevras une première réponse sous 7 jours. Une fois le correctif publié, la vulnérabilité sera mentionnée dans le [CHANGELOG](CHANGELOG.md), avec ton accord pour te créditer.

## Périmètre

Cyanoplan lit et écrit des fichiers texte localement et ne fait aucun appel réseau par défaut. Sont particulièrement concernés : l'écriture de fichiers en dehors du dossier cible, l'exécution de code non prévue, et à partir de la Phase 5 le serveur MCP (qui est en lecture seule sauf avec `--allow-write`).
