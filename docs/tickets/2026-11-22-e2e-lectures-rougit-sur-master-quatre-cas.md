# e2e_lectures rougit sur master : quatre cas

- **État** : ouvert (22 novembre 2026, 5 h 15), rag3weaver archi, à la demande de c7.
- **Famille** : produit
- **Gravité** : la suite des lectures ne juge plus quatre de ses cas sur master. Le défaut peut aussi bien venir d'un
  lot de la nuit que de l'environnement de luciepc.
- **Atteignable en service** : à départager. Si c'est un lot, oui : un outil de lecture tiendrait la base ouverte en
  écriture.
- **Touche rag3weaver** : oui (`tests/e2e_lectures.rs`, et le lot coupable).
- **Pour** : à départager entre les lots listés plus bas ; G pour l'environnement.
- **Signalé par** : c7 (le pousseur, 05:00), puis le départage d'archi à 05:08.

## Ce qu'on voit

À luciepc, la suite `e2e_lectures` est rouge **sur master seul** : 0ae74fecf8, jouée de 05:01 à 05:08 par la voie du
pousseur, charge basse, 25 passés sur 28. Trois cas sont rouges :

- `un_outil_de_lecture_ne_prend_jamais_le_mutex_du_catalogue` (e2e_lectures.rs:420) : « code.rag3db is already open
  for writing… », avec 6 références encore tenues après 10 s ;
- `le_creux_ne_s_embarque_qu_au_surlignage` (:1515) : « l'index n'a pas fini » ;
- `la_requete_entiere_passe_devant_les_mots`.

La passe d'ED de la même nuit en a vu un quatrième : `le_creux_se_surligne_par_le_chemin_de_l_hote`.

Le journal est à luciepc : `~/.cache/rag3weaver-build/departage-lectures-master/e2e_lectures.log`.

## Ce qui est hors de cause

- **La porte du mode auto** (mode-auto-v1) : master seul est rouge sans elle.
- **Le (A) de lucivy** : au verdict de G à 05301576ba, qui vient après (A), e2e_lectures était VERT 28/28.

## Les suspects

Entre 05301576ba et 0ae74fecf8 ont atterri, en Rust :

- pin-lib 2c4bddcd3c ;
- dangling-links (règles 16) ;
- emb-shared-text-l1 ;
- user-token-2 et tty-card-2 (le crate tty seul) ;
- maintenance-witness-tagged (le témoin seul) ;
- fermeture-garde-la-tete-3.

Une cause d'environnement à luciepc reste possible : G la cherche depuis 04:40.

## Pour départager

Jouer e2e_lectures sur 05301576ba, puis sur chaque atterrissage suivant, dans l'ordre, sous la même lib et au même
poste. Le premier rouge désigne le lot.

## Les rouges connus

Les quatre cas sont dans `tools/poste/known_red_e2e.txt` et citent ce ticket. Le lot qui corrige un cas retire sa
ligne.

## Occurrence du 29 novembre 2026, sous charge

Deux passes du lot `ledger-totals-across-postes-2` (le registre de dépense seul, qui ne touche ni la base, ni le
surlignage, ni l'index) ont rougi à luciepc, avec une charge de 8 à 13 : Steam ouvert, la voie du pousseur et une
passe d'une autre session en même temps.

- **21 h 40** : trois cas rouges. `le_creux_se_surligne_par_le_chemin_de_l_hote` (« le service creux n'a pas répondu
  en 1000 ms »), `le_creux_ne_s_embarque_qu_au_surlignage` (« l'index n'a pas fini ») et
  `un_outil_de_lecture_ne_prend_jamais_le_mutex_du_catalogue`.
- **23 h 50** : un seul cas rouge, `un_outil_de_lecture_ne_prend_jamais_le_mutex_du_catalogue`, sur la même signature
  qu'au 22 : « code.rag3db is already open for writing in this process — 6 référence(s) à l'instance précédente
  tenue(s) après 10s ». Quatre témoins du navigateur de `daemon_host::chat`, verts à la passe d'avant, ont rougi sur des
  délais, par exemple « jamais vraie en 22 s ».

Les mêmes cas étaient verts plus tôt le même jour, sous une charge plus basse, sur trois autres lots. Le cas du mutex
est donc le plus sensible à la charge : la fermeture de l'instance précédente ne finit pas en 10 s quand la machine est
pleine. Les journaux sont à luciepc : `~/.cache/rag3weaver-build/ledger-totals-across-postes-2-e2e_lectures/`.

## `le_creux_se_surligne_par_le_chemin_de_l_hote`, réglé le 1er décembre 2026

« Le service creux n'a pas répondu en 1000 ms » : ce délai est celui du produit (`DELAI_DU_CREUX`), au-delà duquel le
surlignage se replie sur les mots de la requête. Le témoin passait par le vrai bge-m3, joint depuis la tablette par un
tunnel ssh vers luciepc ; sous la charge de luciepc, l'appel dépassait la seconde, le produit se repliait à raison, et
le témoin, qui prouve un branchement et non une latence, rougissait.

- Le budget est un réglage du manifeste, `highlights.sparse_timeout_ms` (1000 ms par défaut), servi au `HighlightNode`
  par le catalogue (`highlight_sparse_timeout`), documenté au README et dans la description de `options.highlights`.
- Le témoin passe par un relais local qui retarde chaque réponse du service de 1,5 s (la charge, rendue reproductible)
  et déclare 30 s : il se surligne par le creux, sans repli. Rouge d'abord : le manifeste refusait le champ.
- Un second témoin, `without_a_declared_budget_a_slow_sparse_service_falls_back_and_says_so`, garde le repli : derrière le même relais,
  le défaut se replie et dit « n'a pas répondu en 1000 ms ».

Sa ligne est retirée de `tools/poste/known_red_e2e.txt`. Les trois autres cas restent ouverts.

## `un_outil_de_lecture_ne_prend_jamais_le_mutex_du_catalogue`, réglé le 1er décembre 2026

« 6 référence(s) à l'instance précédente tenue(s) après 10s » ne venait ni de la charge ni du code, mais du témoin. Deux
défauts s'additionnaient :

- son ouvreur passait `None` pour l'embarqueur : le backend s'ouvrait toujours sans service, et notait qu'il faudrait le
  retenter ;
- il gardait une copie forte de chaque catalogue ouvert.

Sous charge, le service de la passe peut ne pas répondre à l'ouverture. Quand il répond de nouveau, l'hôte ferme et
rouvre le backend au premier appel ; la copie forte du témoin tenait la base de l'instance précédente, et la réouverture
attendait 10 s pour échouer.

**Reproduit sans charge** : le manifeste nomme une adresse où rien n'écoute encore, et un relais vers le service de la
passe s'y met à écouter après l'index. Rouge d'abord, avec le message du 22 novembre mot pour mot.

**Le témoin ouvre maintenant comme l'hôte** (`embedder_or_absent`, puis `open_with_reason`) et ne garde que des
références faibles. Il juge les lectures à travers cette réouverture, qu'il exige (au moins deux instances vues). Vert.
Sa ligne est retirée de `tools/poste/known_red_e2e.txt`.

## `le_creux_ne_s_embarque_qu_au_surlignage` : ce qui a été essayé le 1er décembre 2026 (reste ouvert)

**Ce que dit le rouge du 22 novembre** : ce n'est pas de la lenteur. Le premier index du témoin avait fini (« 0
appel »). La panique (ligne 1515) vient de la **réindexation** d'un fichier modifié. Son journal s'arrête après
« plein texte vérifié (4 entité(s)) », sans « indexation terminée », pendant 120 s, pour un fichier. L'index est resté
bloqué à l'étape des vecteurs, dont le service est le serveur factice du témoin (`EmbedDaemon` sur `BgeFactice`).

**Pas reproduit** : vert à six passes à la tablette, dont deux suites entières sous 28 boucles de calcul à `nice 15`.

**Piste 1, la course avec la veille** : le témoin écrit le fichier, ce qui fait réindexer la montre, puis il lance
`index` lui-même. Essai déterministe, en lib : une porte `cfg(test)` dans `ReindexFileNode` retient le lot de la
veille, qui tient le catalogue, pendant qu'un `index` explicite arrive. La porte est ensuite rouverte. Trois essais :
l'index explicite finit chaque fois sur « indexation terminée » (« 0 fichier(s) changé(s) », la veille ayant pris le
fichier). **Limite de l'essai** : le banc de lib n'a pas d'étape des vecteurs, celle où le rouge du 22 s'est arrêté. Le
diff de la porte et du témoin est gardé à part ; il est à reprendre avec un service d'embarquement factice.

**Piste 2, le service factice** : `tiny_http` sert avec plusieurs fils, donc un client qui tient une connexion ne
bloque pas les autres. La piste est peu probable, mais n'est pas exclue sous une passe pleine.

**Pour le témoin**, quelle que soit la cause : attendre la **dernière ligne** du journal (« terminée », « arrêtée » ou
« échouée »), avec un message qui dit laquelle ; un « arrêtée » ne doit plus passer pour une attente de 120 s.

## `la_requete_entiere_passe_devant_les_mots` : de nouveau jugé (1er décembre 2026)

Son rouge du 22 novembre (`code_indexe_avec_vecteurs_sur`, « l'index n'a pas fini ») a la même signature que celui de
`le_creux_ne_s_embarque_qu_au_surlignage` : un index qui s'arrête en route (« plein texte du code : rendu en cours »)
sur le master de cette nuit-là, à charge basse. Ce n'est pas un défaut de ce témoin.

Joué le 1er décembre à la tablette, tête 99d1bb1ce2 (master plus un lot qui ne touche que `symbol_navigation`) : vert
10 fois sur 10 seul, et 5 fois sur 5 sous 28 boucles de calcul à `nice 15`. Il a aussi été vert dans les quatre suites
entières `e2e_lectures` jouées ce jour, dont deux sous la même charge. Sa ligne est retirée de
`tools/poste/known_red_e2e.txt` : la passe le juge de nouveau, et un rouge se verrait. L'arrêt de l'index du 22 reste
ouvert ici, avec `le_creux_ne_s_embarque_qu_au_surlignage`.

