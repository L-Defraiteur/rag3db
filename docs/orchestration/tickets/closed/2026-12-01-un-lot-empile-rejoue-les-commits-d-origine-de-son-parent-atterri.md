# Un lot empilé rejoue les commits d'origine de son parent atterri

- **État** : fermé le 1er décembre 2026 par le lot `pusher-landed-parent-own-commits`. Voir « Fermeture ».
- **Famille** : moteur
- **Gravité** : des lots verts rendus « conflit » pour des commits qui ne sont pas les leurs.
- **Atteignable en service** : oui.
- **Touche rag3weaver** : non (le pousseur, `tools/poste/pusher.sh`).
- **Pour** : codeparsers
- **Signalé par** : le rendu de `describe-highlights-budget` du 1er décembre 2026, 21 h 11.

## Le constat

`describe-highlights-budget` est déposé en pile sur `creux-waits-for-ready` : sa branche porte les commits **d'origine**
de son parent. Le parent atterrit **reposé** (PR 1025) : master porte d'autres versions de ses commits. Puis d'autres
lots touchent `tests/e2e_lectures.rs` (PR 1029, 1030, 1036). Redéposé, `describe` est repris à 21 h 11 : la repose
rejoue aussi les commits d'origine du parent, et bute sur `tests/e2e_lectures.rs`, que ses propres commits ne touchent
pas. Refait sur master avec ses deux seuls commits, il se repose sans conflit.

## Ce qui est attendu

Quand le parent déclaré d'un lot a atterri (`landed.tsv` dit sa tête d'origine), la repose ne rejoue que les commits
propres du lot : `<tête d'origine du parent>..<tête du lot>`.

## Le témoin à écrire, rouge d'abord

Dans `tools/poste/test_pusher.sh` : un parent et un enfant empilé ; le parent atterrit reposé, puis un autre lot
modifie sur master le fichier du parent ; l'enfant, qui ne touche pas ce fichier, se repose et atterrit.

## Fermeture (1er décembre 2026)

La repose excluait déjà les commits d'origine du **parent déclaré**, par sa tête d'origine. `describe` avait été
redéposé avec **un autre** parent : les commits de son premier parent restaient dans sa branche. Le filtre par patch
(`--cherry-pick`) ne les reconnaissait pas, parce que leur version reposée sur master avait un autre contexte, donc un
autre `patch-id`.

`repose` (`tools/poste/pusher.sh`) exclut maintenant aussi les têtes d'origine des derniers lots atterris
(`landed.tsv`, 400 par défaut, `PUSHER_LANDED_EXCLUDED`), avec `--ignore-missing`. Une tête qui n'est pas un ancêtre du
lot n'en retire rien ; une tête absente du dépôt est ignorée.

**Témoin** (`tools/poste/test_pusher.sh`, cas 68) : P change la ligne 4 d'un fichier ; X, atterri avant P, change la
ligne 2, si bien que P atterrit reposé avec un autre contexte ; Y change de nouveau la ligne 4 ; C, empilé sur P et
déposé sans parent, se repose et atterrit. Rouge d'abord (« la repose bute sur lpf.rs », un fichier que C ne touche
pas), puis banc vert.

