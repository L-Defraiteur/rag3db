# Un close() après un commit étiqueté en échec ré-étiquette le document raté

- **État** : ouvert (30 novembre 2026).
- **Gravité** : un document qu'aucune génération n'a validé peut rester servi sous la génération courante.
- **Atteignable en service** : à vérifier : seulement si l'hôte ferme l'index après un `commit_tagged` en erreur sans
  `revert_to` (une mort du processus, elle, ne ferme rien et laisse le fragment en avance, que `tagged_generations`
  voit).
- **Touche rag3weaver** : oui, par son chemin d'échec de `commit_tagged`.
- **Famille** : moteur
- **Pour** : lucivy
- **Signalé par** : lucivy, en écrivant le témoin de mort coupée de la 4.6 (30 novembre 2026)

## Ce qu'on a vu

`commit_tagged(g)` peut échouer après que des fragments ont committé `g` (leur `meta.json` dit `g`, leur
`meta.<g>.json` existe) et avant que la racine nomme `g`. Si l'appelant ferme ensuite l'index normalement,
`ShardedHandle::close()` (lucivy_core/src/sharded_handle.rs) committe **tous** les fragments avec la charge utile de la
génération courante, `g - 1` : le fragment qui porte le document du commit raté dit alors `g - 1`. `tagged_generations`
ne voit plus rien d'anormal, et le document reste servi sous `g - 1`, que la base de l'appelant n'a jamais validé avec
lui. Vu dans le premier jet du témoin `a_tagged_commit_cut_before_the_root_comes_back_bit_for_bit` (un `drop` au lieu
d'une vraie mort) ; comportement antérieur à la 4.6, inchangé par elle.

## À faire

Dans `close()` d'un index étiqueté : ne pas committer un fragment dont `meta.json` est au-dessus de la génération
courante de la racine (ou le ramener à son plancher), et ne committer que les fragments `written`. Témoin rouge d'abord :
`commit_tagged(g)` en échec par la porte `tagged::before_root`, puis `close()`, réouverture : `tagged_generations` dit
le fragment en avance, ou bien l'index est revenu à `g - 1` sans le document.
