# Politique de sécurité

## Versions prises en charge

Seule la dernière version publiée (actuellement la série 1.x) reçoit des correctifs de sécurité.

## Signaler une vulnérabilité

Ne signale pas une vulnérabilité dans une issue publique.

Utilise le signalement privé de GitHub : onglet **Security** du dépôt, puis **Report a vulnerability**. Si ce n'est pas possible, écris à webdufaso@gmail.com. Indique la version concernée, les étapes pour reproduire et l'impact possible.

Tu recevras une première réponse sous 7 jours. Une fois le correctif publié, la vulnérabilité sera mentionnée dans le [CHANGELOG](CHANGELOG.md), avec ton accord pour te créditer.

## Périmètre

Cyanoplan lit et écrit des fichiers texte localement et ne fait aucun appel réseau par défaut. Sont particulièrement concernés :

- l'écriture de fichiers en dehors du dossier du projet ;
- l'exécution de code non prévue, y compris du script dans le site produit par `export` ou `serve` ;
- `serve`, qui n'écoute que sur 127.0.0.1 et ne sert que les pages du site en mémoire ;
- le serveur MCP (`cyanoplan mcp`), dont seuls les outils `add` et `trace` écrivent, et uniquement dans `docs/` ;
- le serveur de langage (`cyanoplan lsp`) et l'extension VS Code / Cursor ;
- `guard --install-hook`, qui écrit un hook git.

## Vérifier un binaire

Chaque version GitHub publie un fichier `SHA256SUMS` ; les paquets npm sont publiés avec une attestation de provenance.

```bash
shasum -a 256 -c SHA256SUMS --ignore-missing
npm audit signatures
```

