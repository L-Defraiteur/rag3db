# Un lot empilé rejoue les commits d'origine de son parent atterri

- **État** : ouvert (1er décembre 2026)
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
