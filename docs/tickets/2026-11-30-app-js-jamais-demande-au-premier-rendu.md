# `app.js` jamais demandé au premier rendu d'une page de l'IDE

- **État** : ouvert le 30 novembre 2026 par la session everything declarative, au rouge du pousseur sur `ed-hive-d0`.
- **Famille** : produit
- **Gravité** : page blanche — une vue de l'IDE reste vide, sans erreur ni requête en vol ; vu quatre fois, sous charge, sur des lots qui ne touchent pas tous l'IDE.
- **Atteignable en service** : non établi : vu dans la suite navigateur du pousseur, pas encore en service.
- **Touche rag3weaver** : oui (le service du bundle par l'hôte, `src/ide.rs`, ou le chargement de la page).
- **Pour** : everything declarative (l'IDE).

## Ce que c'est

Le 30 novembre 2026, 16 h 42, le pousseur joue `ed-hive-d0` (journal à luciepc :
`~/.cache/rag3weaver-build/pusher-20261130-164209-863-ed-hive-d0/navigateur.log`, ligne 423). Le témoin
`daemon_host::apercu_a_chaud::une_tache_se_relit_puis_se_fusionne_dans_l_ide` ouvre `/ide/code/<id>/taches/` et attend
`#vue h1` « Tâches de l'agent » ; en 20 s de calme :

- la vue est vide (`""`), aucune requête en vol, aucune erreur ;
- le document est resté `interactive` ;
- les ressources de la page ne montrent que `["/ide/app.css", 39, 2, 200]` : **`/ide/app.js` n'a jamais été demandé**.

Le même témoin est vert dans la passe de la même tête à luciepc, une heure plus tôt (suite navigateur 93/0), et master
n'a rien changé à l'IDE entre la base du lot et la repose (aucun fichier sous `ui/`, `templates/ide/`, ni `src/ide.rs`).

## Deux autres fois

- **Le 29 novembre 2026, 12 h 52**, avant tout lot de la ruche : le pousseur joue `board`
  (`pusher-20261129-125244-265-board+1/navigateur.log`) ; le témoin
  `ide_card_root_tests::the_card_of_a_root_says_its_root_its_mode_and_its_warning` ouvre la page d'une tâche
  (`/ide/code/<id>/taches/doc`) : les ressources ne montrent que `["/ide/app.css", 7, 4, 200]`. Le lien de la page vers
  `/ide/favicon.png` n'existait pas encore (il est du même jour, 19 h 38) : **le favicon n'en est pas la cause**, ni la
  ruche.
- **Le 30 novembre 2026, vers 18 h**, dans la passe de `ed-hive-d0-2` à luciepc (`journaux-ed/nav-d0r.log`) : le témoin
  `ide_ouvrir_tests::a_folder_opens_from_the_ide_and_is_listed` ouvre `/ide/?ouvrir` : vue vide, document
  `interactive`, seulement `["/ide/app.css", 6, 3, 200]`.

- **Le 30 novembre 2026, 19 h 28**, sur un lot de tty qui ne touche pas l'IDE : le pousseur joue `run-graph`
  (`pusher-20261130-191352-890-run-graph/navigateur.log`) ; le témoin
  `ide_sur_un_depot::l_agent_edite_un_depot_d_a_cote_dans_une_tache_depuis_l_ide` ouvre `/ide/code/<id>/arbre/` : vue
  vide, document `interactive`, seulement `["/ide/app.css", 4, 3, 200]`. **Le défaut rend donc à tort des lots de toutes
  les sessions.**

Sur les 512 journaux navigateur du pousseur à luciepc, le relevé « ressources : seulement app.css » ne paraît que dans
ces deux lots-là (`grep 'ressources\":\[\[\"/ide/app.css\",[0-9]*,[0-9]*,200\]\]'`). Les trois fois, la page est
servie par un hôte de témoin à deux fils (`DaemonServer::new(server, 2)`).

## Pistes

- **Côté hôte** : le bundle servi pendant un rebâti, ou une réponse de `/ide/app.js` jamais émise (une connexion du
  pool de l'hôte prise, le navigateur qui n'émet pas la requête faute de connexion libre vers l'hôte).
- **Côté page** : la balise du script absente du HTML servi pour cette route (une page servie par un autre chemin).

## Ce qui est attendu

Une page de l'IDE charge toujours son script ; si elle ne le peut pas, elle le dit (une page sans script reste vide
sans un mot aujourd'hui).

## Le témoin

À écrire quand la cause est trouvée : la page de la route, servie sous la charge de la suite, demande `app.js` et rend
sa vue ; le journal du témoin relève les ressources demandées (il le fait déjà : `ressources`).
