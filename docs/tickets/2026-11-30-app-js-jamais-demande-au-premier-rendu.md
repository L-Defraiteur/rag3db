# `app.js` jamais demandé au premier rendu d'une page de l'IDE

- **État** : ouvert le 30 novembre 2026 par la session everything declarative, au rouge du pousseur sur `ed-hive-d0`.
- **Famille** : produit
- **Gravité** : page blanche — une vue de l'IDE reste vide, sans erreur ni requête en vol ; vu une fois, sous charge.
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
