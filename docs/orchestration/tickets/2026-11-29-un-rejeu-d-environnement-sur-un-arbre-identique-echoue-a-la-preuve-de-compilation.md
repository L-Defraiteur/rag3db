# Un rejeu d'environnement sur un arbre identique échoue à la preuve de compilation

- **État** : ouvert (29 novembre 2026, orchestration).
- **Gravité** : défaut — un lot vert rendu rouge par le pousseur lui-même.
- **Atteignable en service** : oui.
- **Touche rag3weaver** : non (le pousseur et `passe_epinglee.sh`, `tools/poste/`).
- **Famille** : moteur
- **Pour** : à attribuer par l'orchestration (le pousseur).
- **Signalé par** : c7.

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
