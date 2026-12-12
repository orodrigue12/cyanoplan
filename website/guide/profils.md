# Profils de projet

`cyano init --profile <profil>` adapte le modèle au type de projet. Tous partent du même exemple fil rouge (gestion de commandes) et passent `cyano check` sans avertissement.

| Profil | Pour | Ce qui change par rapport au modèle complet |
|---|---|---|
| `web` (défaut) | Application web | Rien : le modèle complet, de la vision à l'UX/UI |
| `mobile` | Application mobile | Exigences hors ligne et notifications, règle RG-008, wireframe du suivi, ADR sur la plateforme |
| `api` | API / back-end | Pas de couche 07-ux-ui ni d'écrans, sécurité dans `openapi.yaml`, ADR sur le versionnage et l'authentification |
| `saas` | SaaS multi-locataire | Isolation des locataires et abonnement (RG-008, RG-009), ADR sur l'isolation des données |
| `entreprise` | Système d'entreprise | Habilitations par rôle et journal d'audit (RG-008, RG-009), ADR sur les habilitations |

Le profil choisi est enregistré dans `cyanoplan.json` (`"profile"`). Il fixe aussi les couches attendues : le profil `api` n'a pas de couche `07-ux-ui`.

## Ajouter un profil

Les profils sont décrits dans le dossier `profiles/` du dépôt : un manifeste `profile.json` (fichiers retirés, petites modifications du modèle) et les fichiers ajoutés. Un nouveau profil doit passer `cyano check` sans avertissement : la suite de tests le vérifie. Voir le [guide de contribution](https://github.com/orodrigue12/cyanoplan/blob/main/CONTRIBUTING.md).
