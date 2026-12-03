# S3 validé et déposé — reprise t0w3r-2 du 2 décembre au soir

**Mise à jour du 3 décembre :** le conflit Cargo a été diagnostiqué, la composition avec M1 requalifiée et S3
redéposé sur une branche neuve, tête `69584d546f`. Lire
[le relevé du 3 décembre](../03-12-2026/02-s3-requalifie-et-redepose.md) avant de reprendre.
Le présent document conserve l'état du dépôt du 2 décembre.

## État vérifié

S2 est fusionné par PR 1174 (`f4f3ba741a`), les logos par PR 1172 (`54f13cf800`). S3 est **en file**, pas
fusionné : `site-accounts-s3`, branche `t0w3r-2/02-12-2026-accounts`, tête exacte
`309d514db4c06704afdffc1c9a00db1dd26b8f65`. Queue et log relus à luciepc après le dépôt ; absent de landed.
Le redépôt conserve le rang du premier dépôt, le 2 décembre à 22 h 45.

Le dépôt initial `d942f5c657` a été retiré avant sa prise pour corriger l'heure de validation d'un jeton reçu
après l'échange réseau. Le témoin retardé est rouge sur `bef0e35c45` (401 au lieu de 302), puis vert : un jeton
émis pendant l'échange est accepté, un jeton expiré pendant l'échange est refusé. Les contrôles `iat` et `exp`
ne sont pas relâchés.

Le détail de la brique et des autres preuves est dans `05-reprise-s3.md`, présent sur la branche du lot en
attendant sa fusion :

```sh
git show origin/t0w3r-2/02-12-2026-accounts:docs/luciformresearch-site/02-12-2026/05-reprise-s3.md
```

## Validation sur la tête déposée

Tout à luciepc, sous `poste cpu`, mémoire de validation 32 Gio, huit jobs, délais explicites, lib figée depuis
`lib-des-passes`. Le target unique de session a été repris par la garde existante depuis l'ancrage S2 ; les
paquets locaux ont été reconstruits avant les preuves finales.

| Contrôle | Verdict |
| --- | --- |
| `check_features` | VERT 9/9, tête exacte, arbre propre |
| lib, filtre `accounts` | 15 passés, 0 échec, 0 sauté |
| lib, filtre `public_entry` | 11 passés, 0 échec, 0 sauté |
| suite exigée `e2e_code_sync` | 2 + 27 passés, 0 échec, 0 sauté |
| refus existant d'une entité cherchable sans contenu | 1 passé avant le dernier correctif de temps, fichiers concernés inchangés |
| tickets | VERT |

Le vrai hôte connecte/déconnecte un navigateur et garde `/etat` refusé sans jeton local. Le backend garde
identité, compte et session en transaction, ne fusionne pas deux sujets par courriel, survit à la réouverture et
annule le compte/identité si la session échoue. Aucun jeton de session brut ne persiste.

Archives à luciepc : `~/.cache/rag3weaver-build/archives/site-accounts-s3-309d514db4-02-12-2026/`.
Les quatre journaux finaux sont `s3-check-features-final.log`, `s3-accounts-final.log`, `s3-host-final.log` et
`s3-e2e-code-sync-final.log`. Les journaux rouges sont conservés dans le même dossier.

## Reprendre

- Ticket S3 : `docs/luciformresearch-site/tickets/2026-12-02-s3-la-connexion-google-et-les-comptes.md`.
  Ne pas le fermer avant fusion réelle et information d'arbre principal.
- Worktrees tablette et luciepc : `~/git_workspaces/t0w3r/02-12-2026-accounts`, branche et tête ci-dessus.
  Target à luciepc : `~/.cache/rag3weaver-build/target-t0w3r-2`. Ressources conservées pour inspection/reprise ;
  aucune passe de cette session ne tourne au relevé.
- Relire queue/log/landed et la boîte `pusher/inbox/t0w3r-2.txt` avant tout rejeu ou dépôt. Si déjà pris, ne pas
  retoucher le lot. Un rouge se diagnostique avant rejeu ; un lot reposé reçoit un nouveau nom de branche et
  une attestation sur sa nouvelle tête. Jamais de force push.
- Confirmer la fusion par son SHA de master et la PR, pas seulement par un nom dans landed.
- S4 reste séquentiel : son ticket et `lib/api.ts` ont été relus. Repartir d'un worktree neuf depuis le master
  qui contient S3 ; son routage partagé et l'identité des personnes ne doivent pas être reconstruits en parallèle.
  Aucun fichier du dépôt du site n'a été changé pendant cette reprise.

Les deux suivis sont sur la branche de S3 : raccordement de `SecretSource` au futur `HandleSource`/coffre,
et course dans la réservation des places publiques héritée de S2, à corriger avant mise en ligne. Leurs tickets
vivent sous `docs/luciformresearch-site/tickets/` et sont référencés dans `05-reprise-s3.md`.

Tous les essais utilisent des identifiants synthétiques et un faux fournisseur local. Aucun secret réel créé,
lu ou migré, aucun appel Google, aucun déploiement. L'hébergement, les secrets et la mise en ligne restent à Lucie.
