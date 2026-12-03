# S3 requalifié et redéposé le 3 décembre

**État plus récent :** S3 a été rendu à 04:01:12 pour parent M1 rouge, sans rejeu de S3.
Lire [l'attente du parent](03-attente-du-parent-m1.md) avant de reprendre. Le présent relevé conserve
la qualification et le dépôt de 03:35.

## Diagnostic et composition

Le rendu de 03:13:14 est un conflit Cargo lors de la composition de M1 puis S3 sur master `554dfab1a0`.
M1 rend `getrandom` non optionnel et enlève `dep:getrandom` de `daemon` ; S3 y ajoute `dep:ring`.
La résolution garde M1 intégralement, sans réintroduire `dep:getrandom`, et ajoute seulement `dep:ring` à
`daemon`. Les dépendances, les autres features et les déclarations de tests sont comparées à la base M1.
Les apports glob/Money sont conservés. Le code `accounts` et ses schémas sont identiques à `309d514db4`.

Le rouge navigateur précédent et ses rejeux verts restent distincts : aucun témoin n'est sauté ou affaibli.
Le pousseur a aussi rencontré le témoin de boîte de tâche dans la passe M1 sans S3 et traite son verdict lui-même.
Aucun lot mémoire ni worktree du pousseur n'est modifié.

Le diagnostic détaillé est dans le ticket S3 et `03-12-2026/01-reprise-s3.md` sur la nouvelle branche,
en attendant son atterrissage :

```sh
git show origin/t0w3r-2/03-12-2026-accounts-r3:docs/luciformresearch-site/tickets/2026-12-02-s3-la-connexion-google-et-les-comptes.md
```

## Validation figée

Tête `69584d546f4acc9d92d9f1a2c6718bfd290a98c3`, arbre propre, WT neuf basé sur
`ad59a585774f1b4b41bc5733c9b6a0387922db21` (M1 reposé par le pousseur sur `554dfab1a0`).
Toutes les validations passent à luciepc sous `poste cpu`, mémoire 32 Gio, huit jobs, délais explicites,
target unique repris par la garde et lib du magasin figée au lancement.

| Contrôle | Verdict |
| --- | --- |
| Comptes | 15 passés, 0 échec, 0 sauté |
| Entrée publique, vrai hôte compris | 11 passés, 0 échec, 0 sauté |
| Secret | 21 passés, 0 échec, 0 sauté |
| `money_field` natif | 6 passés, 0 échec, 0 sauté |
| `check_features` | VERT 9/9, SHA exact, arbre propre |
| `e2e_code_sync` | 2 + 27 passés, 0 échec, 0 sauté |

Archives : `~/.cache/rag3weaver-build/archives/site-accounts-s3-69584d546f-03-12-2026/` à luciepc.
Chaque journal porte le suffixe `69584d546f`. `previous-train/` conserve les preuves du train navigateur
initial et de ses trois relances avec un manifeste SHA256SUMS. Les anciennes archives `309d514db4` restent intactes.

## Reprendre

S3 est redéposé le 3 décembre à 03:35:20 sous le même id `site-accounts-s3`, avec son rang du rendu conservé.
Queue/log/landed relus après dépôt : tête `69584d546f`, **en file, non fusionnée**.

- Branche neuve : `t0w3r-2/03-12-2026-accounts-r3` ; anciens noms et preuves conservés, aucun force push.
- WT tablette et luciepc : `~/git_workspaces/t0w3r/03-12-2026-accounts-r3` ; target
  `~/.cache/rag3weaver-build/target-t0w3r-2` ; journaux courants sous `t0w3r-2/03-12-2026/` au même cache.
- Parent explicite : `memoire-secret-fields-m1`, encore en file au relevé. Ne pas traiter M1 comme fusionné
  sur la seule foi de la composition qualifiée ; vérifier sa PR et son SHA de master dans landed.
- Lire queue/log/landed et la boîte `t0w3r-2` avant tout rejeu ou redépôt. Si le lot est pris, ne pas le modifier.
- S4 reste en attente de fusion S3. Ne pas fermer le ticket S3 avant fusion réelle et information d'arbre principal.

Aucun secret réel lu, créé ou migré ; aucun déploiement. Les opérations réservées à Lucie restent en attente.
