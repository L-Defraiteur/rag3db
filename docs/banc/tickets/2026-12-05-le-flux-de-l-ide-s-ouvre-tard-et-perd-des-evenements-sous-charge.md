# Le flux de l'IDE s'ouvre tard et perd des événements sous charge

- **État** : ouvert le 5 décembre 2026, non reproduit de façon déterministe.
- **Famille** : produit (et témoins instables)
- **Gravité** : sous charge, une page de l'IDE ne voit pas ce que l'hôte publie : un fil de tâche qui ne montre jamais
  sa conclusion, des jetons perdus, un flux qui ne s'ouvre pas en 20 s. Les témoins navigateur qui l'attendent rougissent
  au hasard dans les trains du pousseur.
- **Atteignable en service** : oui, toute page qui suit le flux `/ide/flux` (le `SharedWorker` `flux-worker`, ou le flux
  propre à la page), sur un hôte chargé.
- **Touche rag3weaver** : oui, le flux de l'hôte (`/ide/flux`, reprise par `Last-Event-ID`) et sa lecture par l'IDE
  (`ui/ide/lib/host.ts`, `lib/flux-worker.ts`).
- **Pour** : à attribuer par l'orchestration (hôte et IDE).
- **Signalé par** : banc, le 5 décembre 2026, à la demande de l'orchestration (deux témoins classés instables par le
  pousseur à 16 h 29).

## Les quatre symptômes

| témoin | où | ce qui manque |
|---|---|---|
| `hive_demo_path_tests::the_demo_path_works_end_to_end_on_a_fake_model` | train `t0w3r-template-plan-infra+1`, 5 décembre | l'hôte a fini le pas (« 1 pas, fait sans plan »), la page n'affiche jamais la conclusion (20 s de calme) ; le fil n'est lu que deux fois, au début |
| `apercu_a_chaud::une_tache_se_relit_puis_se_fusionne_dans_l_ide` | même train | fil vide 120 s, « l'équipier attend » ; la première lecture `/ide/teammate` a mis 20 s |
| `atelier_fichiers::tests::the_context_gauge_follows_each_model_call_says_its_percentage_and_survives_a_restart` | suite navigateur sous charge, 1 fois sur 3 | « flux : ouvert » jamais vrai en 21 s |
| `chat::tests::passe_la_borne_du_worker_le_texte_repris_dit_ce_qui_lui_manque` | suite navigateur sous charge, 2 fois sur 3 | un jeton perdu : « douze » manque entre « un deux » et « treize », après l'ouverture de la fenêtre |

À noter aussi : le témoin `un_worktree_attache_parait_sous_depots_sans_recharger_la_page` a rougi dans une passe de
composition le même jour, sur la même attente : « flux : ouvert ».

## Ce qui est exclu

- **Une course dans la page de la tâche** (`TaskThread.tsx`), première hypothèse : écartée à la lecture. `load()` relit
  déjà le fil juste après la première réponse de `/ide/teammate`, puis la page s'abonne au flux.
- **La charge CPU seule** : les deux témoins du train restent verts 5 fois sur 5, seuls, sous 18 boucles CPU, et 3 fois
  sur 3 dans la suite navigateur entière sous la même charge.
- **Un verrou de l'hôte** : les piles relevées à 30 s pendant le rouge de l'aperçu ne montrent aucun thread d'équipier
  bloqué ni aucun verrou attendu par plusieurs threads.

## Journaux

À luciepc, sous `~/.cache/rag3weaver-build/` :
- `journaux-tty/banc-instables-20261205/` : le train rouge, gardé avant tout rejeu (`navigateur.log`, avec les piles de
  l'hôte lues à 15:05:20) ;
- `banc-instables-reproduction-20261205-1728/` : les deux témoins seuls, 5 fois sous charge, verts ;
- `banc-instables-reproduction-20261205-1745/` : la suite entière, 3 fois sous charge, avec les deux autres rouges.

## Ce qu'il faut d'abord : que le prochain rouge se diagnostique seul

Le rouge n'est pas reproductible à la demande. Il faut donc que le prochain dise où le flux s'est arrêté :
1. **côté page** : un anneau des derniers événements du flux reçus par la page, exposé sur `window.__ide` (sujet,
   backend, genre, numéro d'événement, heure), plus l'état du flux et ses reconnexions ;
2. **côté hôte** : le dernier numéro d'événement publié pour la tâche, et le nombre d'abonnés du flux ;
3. **côté témoins** : le pilote navigateur (`daemon_host/navigateur.rs`) joint ces deux relevés à son diagnostic quand
   une attente expire.

Avec eux, on saura si l'événement n'est jamais publié, publié mais jamais reçu, ou reçu mais non traité. Le correctif
viendra ensuite.

## Comment le vérifier

Les quatre témoins ci-dessus verts dans trois trains de suite. Et un témoin déterministe dès que la cause est connue,
par exemple un flux coupé puis repris par CDP pendant que l'hôte publie : rien ne doit être perdu.

## Une troisième occurrence, le 5 décembre au soir (archi)

Dans la passe du lot `show-menu-act-3` (tête `f96668ff32`), à luciepc, pendant que trois autres passes tournaient :
`daemon_host::atelier_fichiers::tests::the_context_gauge_follows_each_model_call_says_its_percentage_and_survives_a_restart`
a rougi à l'étape navigateur (116 verts, 1 rouge) sur la même signature : « flux : ouvert » jamais vrai en 20 s
(`navigateur.rs:655`). Rejoué seul juste après, sur la même tête, il est vert en 3,6 s. Le journal du rouge est gardé à
luciepc : `~/.cache/rag3weaver-build/archi-notes/garde/show-menu-act-3-nav-rouge.log`.
