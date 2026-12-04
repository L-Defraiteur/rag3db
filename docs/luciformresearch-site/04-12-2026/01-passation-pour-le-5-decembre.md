# Passation t0w3r-2 du 4 décembre — reprise le 5 au matin

## Pause et périmètre

Pause demandée par Lucie pour le 4 décembre. Travail de sauvegarde et de passation réalisé exclusivement
sur luciepc. Aucun nouveau travail produit, build, essai, appel payant ou rejeu. Aucun dépôt dans la file,
aucune fusion, aucun commit dans l'arbre principal. Aucun secret, donnée privée, vidéo ou target publié.

## Depuis la dernière passation

Aucun changement produit depuis le constat d'attente `9810410cb8` du 3 décembre. La documentation d'attente
est atterrie par PR 1245, commit `cd81c9d6ed` selon log/landed ; cela ne fusionne pas S3.
Le relevé du 4 décembre confirme que S3 et son parent M1 sont absents de la queue et de landed.
Dernier verdict S3 : **04:01:12 le 3 décembre, parent M1 rouge ; S3 n'a pas été rejoué**.
Mémoire détient le diagnostic de M1 et doit signaler le déblocage. La reprise générale ne vaut pas ce signal.

## Réalisé et qualification conservée

S3 implémente les comptes déclarés, OIDC/PKCE, cookies de session opaques, révocations et le backend accounts.
Le conflit Cargo avec M1 est résolu dans la composition qualifiée : `getrandom` reste non optionnel,
`dep:getrandom` n'est pas réintroduit dans daemon et `dep:ring` y est ajouté. Money, les dépendances M1
et leurs déclarations de tests sont conservés. Le code des comptes est identique à la tête originale `309d514db4`.

Tests effectivement exécutés le **3 décembre** sur `69584d546f`, sous poste cpu à luciepc :

| Contrôle | Résultat conservé |
| --- | --- |
| Comptes | 15 passés, 0 échec, 0 sauté |
| Entrée publique | 11 passés, 0 échec, 0 sauté |
| Secret | 21 passés, 0 échec, 0 sauté |
| Money natif | 6 passés, 0 échec, 0 sauté |
| Features | VERT 9/9, SHA exact, arbre propre |
| Synchronisation du code | 2 + 27 passés, 0 échec, 0 sauté |

Le 4 décembre, seule la présence des archives et leurs lignes de résultats ont été relues : **aucun test
ni build rejoué**. Ces preuves ne valident pas une nouvelle tête de M1 ou de master. Le rouge navigateur du
parent et celui du train précédent ne sont pas un résultat d'exécution de S3.
Aucun essai OAuth réel, aucun secret réel créé, lu ou migré, aucun déploiement.

## WIP, blocage et tickets

- S3 attend le signal de Mémoire sur `memoire-secret-fields-m1` ; ne pas relancer une passe identique,
  rattester ou redéposer S3 pendant cette attente.
- Ticket S3, diagnostic Cargo compris, sur la branche qualifiée :
  `docs/luciformresearch-site/tickets/2026-12-02-s3-la-connexion-google-et-les-comptes.md`.
- S4 n'est pas commencé ; il attend la fusion réelle de S3. Ticket :
  `docs/luciformresearch-site/tickets/2026-12-02-s4-le-formulaire-de-contact.md`.
- Les suivis de résolution des secrets par HandleSource et de réservation des places publiques restent
  les tickets du 2 décembre présents sur la branche S3. Ils ne sont pas corrigés par cette passation.
- Hébergement, secrets, textes, S5/S6 et mise en ligne restent soumis aux décisions et opérations de Lucie.

## PC, branches et SHA distants vérifiés

| Chemin absolu à luciepc | Branche distante | SHA |
| --- | --- | --- |
| `/home/lucied/git_workspaces/t0w3r/03-12-2026-accounts-r3` (détaché) | `t0w3r-2/03-12-2026-accounts-r3` | `69584d546f4acc9d92d9f1a2c6718bfd290a98c3` |
| `/home/lucied/git_workspaces/t0w3r/03-12-2026-accounts-wait` | `t0w3r-2/03-12-2026-accounts-wait` | `9810410cb8d8621c1300151523d18217efa5a428` |
| `/home/lucied/git_workspaces/t0w3r/02-12-2026-accounts` | `t0w3r-2/02-12-2026-accounts` | `309d514db4c06704afdffc1c9a00db1dd26b8f65` |
| `/home/lucied/git_workspaces/t0w3r/02-12-2026-public-entry` (détaché, historique S2) | `public-entry/02-12-2026-search` | `c72354a71d962e45a92e3bdc8c5968c49d9a565d` |

Ces quatre arbres sont propres au relevé. Aucun changement produit publiable non sauvegardé trouvé sur PC.
Les worktrees P0 systemd sous le même dossier t0w3r appartiennent à t0w3r-main : ni modifiés ni publiés ici.

Cette passation vit dans `/home/lucied/git_workspaces/t0w3r/04-12-2026-handoff`, branche
`t0w3r-2/04-12-2026-handoff`, depuis `9810410cb8`. Son SHA final est fourni avec l'accusé de sauvegarde et
se retrouve par `git ls-remote origin refs/heads/t0w3r-2/04-12-2026-handoff`.
Elle est poussée sur sa branche seulement, sans enqueue ni fusion.

## Preuves et ressources à garder sur PC

- `/home/lucied/.cache/rag3weaver-build/archives/site-accounts-s3-69584d546f-03-12-2026/` : qualification
  et `previous-train/` avec preuves navigateur initiales et trois relances, manifeste SHA256SUMS.
- `/home/lucied/.cache/rag3weaver-build/archives/site-accounts-s3-309d514db4-02-12-2026/` : preuves antérieures.
- `/home/lucied/.cache/rag3weaver-build/t0w3r-2/03-12-2026/` : journaux courants de qualification.
- `/home/lucied/.cache/rag3weaver-build/target-t0w3r-2` : target unique conservé localement, jamais publié.
- Journaux du pousseur, notamment `pusher-20261203-032949-452-memoire-secret-fields-m1` et queue/log/landed.

Aucune commande de projet active repérée pour les chemins de cette session ou son target ; aucun verrou actif
revendiqué par cette session, aucun équipier lancé. Les services et commandes des autres propriétaires restent
intacts. Aucun nettoyage de worktree, preuve, target ou administration Git pendant la pause.

Hors PC, un essai diagnostique historique `~/git_workspaces/t0w3r/03-12-2026-accounts-r2` sur la tablette
avait des conflits documentaires issus de l'application du delta S3 sur master seul. Il n'est ni qualifié ni
à déposer. Son état n'a pas été réinspecté, conformément à l'exclusivité luciepc. Les sources produit originales
sont déjà publiées sur les branches ci-dessus ; aucune nouvelle contribution produit unique connue dans cet essai.

## Première action utile le 5 décembre

Lire le signal et le ticket de Mémoire, puis relire queue/log/landed et la boîte t0w3r-2 à luciepc.
Sans déblocage explicite du parent, conserver l'attente, sans nouveau test ou dépôt S3.
Après signal, vérifier la tête réellement livrée de M1, sa PR et son ascendance dans master ; comparer cette
composition à celle qualifiée (`ad59a58577` + S3). Si elle diffère, repartir d'un WT neuf et qualifier la différence
avant un redépôt normal. Ne pas fermer S3 avant sa fusion réelle. S4 ne démarre qu'après cette fusion.
