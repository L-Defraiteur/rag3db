# Un rejeu d'environnement sur un arbre identique échoue à la preuve de compilation

- **État** : fermé le 1er décembre 2026 par le lot `pusher-single-step`. Voir « Le constat, refait » et « Fermeture ».
- **Gravité** : défaut — un lot vert rendu rouge par le pousseur lui-même.
- **Atteignable en service** : oui.
- **Touche rag3weaver** : non (le pousseur et `passe_epinglee.sh`, `tools/poste/`).
- **Famille** : moteur
- **Pour** : à attribuer par l'orchestration (le pousseur).
- **Signalé par** : le rendu de `backend-tables` du 29 novembre 2026, 21 h 46.

## Le constat

Le 29 novembre, le lot `backend-tables` est rejoué à 21 h 25 : « rouge d'environnement » (le démon `sccache` pris pour un
descendant laissé, ticket du même jour), donc rejeu. Le rejeu repose le même arbre ; git ne réécrit pas les fichiers
inchangés, cargo ne recompile rien (« Fresh »), et la garde de `passe_epinglee.sh` (ligne 273,
`grep -Eq '(Checking|Compiling) rag3weaver '`) rend « ROUGE pas de Checking ni de Compiling rag3weaver » à 21 h 46. Le lot
est rendu, alors que sa passe a été jouée entière et verte au premier essai sur le même arbre.

## Ce qui est attendu

La preuve dit que le binaire testé est celui de la tête testée. Un « Fresh » de cargo sur une empreinte déjà bâtie pour
cette même tête dans ce même target est une preuve valable : la garde l'accepte quand le target porte la tête testée
(par exemple un fichier `tete-batie` écrit après le bâti, comparé à la tête reposée), et la refuse sinon.

## Le témoin à écrire, rouge d'abord

Deux passes de suite sur le même arbre dans le même target : la seconde est verte à la preuve ; une passe sur une autre
tête dont cargo dirait « Fresh » (target d'une autre tête) reste rouge.

## Le constat, refait (1er décembre 2026)

Le constat ci-dessus ne tient pas. Le `touch src/lib.rs` qui précède la preuve (`passe_epinglee.sh`, depuis le
15 novembre) fait recompiler rag3weaver même sur un arbre identique. Les journaux du 29 novembre à luciepc
(`log.tsv` du pousseur, dossiers `pusher-20261129-21*-backend-tables`) disent autre chose :

- **21:25:41** : `backend-tables` pris (train de 1), passe 212543 (repose f4596b67b9). Elle finit à 21:30:42, ROUGE
  témoin ; course du confineur ; rejeu d'environnement 212543-2 (6a860c4e80), de 21:32:33 à 22:16:58 ;
- **21:26:02** : « CRÉNEAU UNIQUE » au journal du pousseur ;
- **21:27:02** : `backend-tables` **pris à nouveau**, alors que la passe 212543 tournait encore ; passe 212704
  (6a860c4e80), de 21:32:03 à 21:46:58 ;
- la preuve de 212704 dit « Blocking waiting for file lock on build directory », puis « Finished » sans Checking :
  212543-2 bâtissait rag3weaver dans le même target, et 212704 l'a trouvé « Fresh ».

**Prouvé** : la double prise, et deux passes du même lot en même temps dans un même target. **Probable, non prouvé** :
un redémarrage du service à ce moment (le journal du service du 29 novembre n'est plus conservé). L'unité
`rag3weaver-pusher.service` (`ExecStart=… pusher.sh run`, `KillMode=process`) tue au redémarrage le bash de la boucle,
mais laisse vivre le pas en cours, `$(step)`, et sa passe. `pusher.sh run` n'avait aucune garde d'instance : la
nouvelle boucle remettait `taken.tsv` à zéro et reprenait le lot, toujours en file.

**L'unité reste ainsi.** Elle est hors du dépôt (configuration système de luciepc, la changer demande le mot de Lucie),
et `KillMode=process` laisse justement finir une passe en cours à un redémarrage ; la garde ci-dessous la rend sûre.

## Fermeture (1er décembre 2026)

`tools/poste/pusher.sh`, `step_once` (appelée par `step` et par la boucle `run`) :

- le pas écrit son pid dans `step.pid` au début, et l'ôte à la fin ;
- l'écriture se fait sous un verrou court, jamais hérité : un verrou tenu survivrait au pas dans sccache ou la passe ;
- un pas qui trouve dans `step.pid` un processus vivant `pusher.sh` ne prend aucun lot. Il écrit une fois au journal
  « attend un pas vivant », avec le pid, et la boucle attend ;
- un pid mort est ignoré.

**Témoin** (`tools/poste/test_pusher.sh`, cas 64) : un faux pas vivant tient `step.pid`. Le pas suivant ne prend
aucun lot, et le journal le dit une seule fois. Le faux pas parti, le lot est pris et atterrit, et `step.pid` est ôté.
Rouge d'abord (le lot pris et poussé malgré le pas vivant), puis banc vert, 146 cas.

