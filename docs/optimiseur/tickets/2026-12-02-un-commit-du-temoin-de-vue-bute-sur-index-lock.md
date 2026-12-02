# Un témoin de vue bute sur `index.lock` sous la lib entière, et deux témoins `view_follows` tombent sous charge

- **État** : ouvert (2 décembre 2026, écrit par G)
- **Pour** : arbre principal (les vues de l'hôte, `src/daemon_host/invocation.rs`)
- **Famille** : produit (les témoins de l'hôte)
- **Gravité** : faible. Deux rouges intermittents dans la lib entière ; ils ne touchent pas le produit, mais un lot
  sans rapport voit sa passe rougir.
- **Atteignable en service** : non (le dépôt de chaque témoin est temporaire)
- **Touche rag3weaver** : oui (`src/daemon_host/invocation.rs`, ses témoins)

## Ce que c'est

Le 2 décembre 2026 à luciepc, la lib entière de `money-core` (tête `5d6ca00fab`, sur master `b045e7a11e`, `-j 8`,
avec les features des passes) a rougi d'un seul témoin, étranger au lot :

```
daemon_host::invocation::tests::a_landed_view_whose_head_moved_on_is_kept
git ["commit", "-q", "-m", "le lot atterri"] : fatal : Impossible de créer
'/tmp/.tmph39PUC/B/rag3db-essai/.git/worktrees/02-12-2026-i/index.lock' : Le fichier existe.
```

Le témoin ouvre une vue sur un worktree, puis y commite. Un `git` lancé par l'hôte sur ce worktree, après
l'ouverture de la vue, tient visiblement l'index au même moment. C'est une course : rejoués huit fois de suite, seuls
(`-- daemon_host::invocation::tests`), les 44 témoins du module sont verts sept fois.

La huitième passe a duré 584 s, contre 45 s pour les autres. Deux autres témoins y ont rougi :
`view_follows::a_write_in_a_views_worktree_is_followed_by_a_kernel_event_and_seen_under_the_view` et
`view_follows::a_write_the_moment_the_view_is_written_is_seen_by_a_kernel_event`. La machine portait alors d'autres
passes. C'est la même famille que le ticket fermé `2026-11-22-la-carte-de-progression-tombe-sous-la-charge`.

## Ce qu'il faut

1. Le témoin attend que l'hôte ait fini ce qu'il lance sur la vue avant d'y commiter, par un signal de l'hôte et pas
   par une attente fixe. À défaut, le commit du témoin réessaie sur `index.lock`, en le disant.
2. Le délai des deux témoins `view_follows` se lit sous charge : borne trop serrée, ou événement noyau perdu. Leur
   journal d'échec dit lequel des deux.

## Témoin

Le témoin `a_landed_view_whose_head_moved_on_is_kept` est vert vingt fois de suite dans la lib entière à `-j 8`, et
les deux `view_follows` le sont sous `poste cpu` à côté d'une autre passe.
