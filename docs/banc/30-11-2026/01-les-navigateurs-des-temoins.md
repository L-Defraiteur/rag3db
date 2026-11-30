# Les navigateurs des témoins : un par témoin aujourd'hui, un service demain

30 novembre 2026, au soir. Une étude, sans changement de code. La machine `luciepc` échangeait (37 Gio de swap)
pendant que plusieurs suites navigateur tournaient en même temps, et c'est la piste principale du défaut d'`app.js`
jamais demandé. Le pilote des témoins (`src/daemon_host/navigateur.rs`) est lu ici, pas modifié.

## Ce que fait le pilote aujourd'hui

- **Un Chromium par témoin.** `Navigateur::lancer` est appelé 95 fois dans `src/`. Chaque appel lance un navigateur
  neuf, avec un profil temporaire (`tempfile::tempdir`) et `--remote-debugging-pipe`, puis le tue à la fin du
  témoin (`impl Drop` : `kill` puis `wait` du seul processus principal).
- **Le navigateur choisi** : `RAG3WEAVER_NAVIGATEUR`, sinon le premier de `CANDIDATS` trouvé dans le `PATH`
  (`chromium` d'abord), sinon le Chromium de Playwright. À luciepc, c'est donc **`/usr/bin/chromium`, le Chromium
  complet**, alors que `~/.cache/ms-playwright` y a aussi `chromium_headless_shell-1208` et `-1217`, plus légers.
- **Les témoins tournent en parallèle**, autant que les fils de test (`cargo test` : le nombre de cœurs alloués,
  cinq sous `poste cpu`). Rien ne borne le nombre de navigateurs vivants entre deux suites lancées en même temps.

## Les mesures

### Un témoin, vu de près (sonde `ps`, toutes les 0,5 s, deux témoins)

Un témoin fait vivre **une dizaine de processus** : le navigateur, deux zygotes, un processus graphique (SwiftShader),
deux utilitaires (réseau, stockage), puis un processus de rendu par page.

| processus | mémoire résidente |
|---|---|
| navigateur | 231 Mio |
| deux zygotes | 52 Mio chacun |
| graphique | 78 Mio |
| réseau | 86 Mio |
| stockage | 46 Mio |
| un rendu par page | 74 à 176 Mio |
| **en tout, une page** | **environ 930 Mio** (en résident ; la mémoire partagée y est comptée plusieurs fois) |

Il vit **une à deux secondes**. Rien ne reste après le témoin, ni orphelin ni gestionnaire de plantage.

### Une suite entière (`scripts/temoins_navigateur.sh`, 94 témoins, 103 s, à `2c303598ef`)

Échantillonnée tous les dixièmes de seconde, sur les seuls navigateurs dont le profil est sous le `TMPDIR` propre à la
mesure (aucun navigateur d'une autre suite n'est compté) :

- **106 navigateurs lancés** pour 94 témoins ;
- **jusqu'à 7 en même temps**, 4 en médiane ;
- **aucun vivant** cinq secondes après la suite.

Les processus de rendu y sont sous-comptés : ils vivent moins que l'intervalle. L'empreinte d'une page se lit donc sur
la sonde d'un témoin. **Une suite tient de 4 à 7 navigateurs complets à la fois, soit 3 à 6 Gio**, et deux suites en
même temps le double. C'est ce qui pousse une machine déjà chargée à échanger.

### Un navigateur par page, ou un navigateur et un contexte isolé par page

Mesuré à part (`chrome-headless-shell` de Playwright, la même petite page de 2 000 nœuds dans chaque page, mémoire
proportionnelle PSS de tous les processus lancés) :

| pages | un navigateur par page | un navigateur, un contexte isolé par page (`Target.createBrowserContext`) |
|---|---|---|
| 4 | 430 Mio, 28 processus, 546 ms pour tout | 253 Mio, 10 processus, 314 ms |
| 12 | 1 019 Mio, 84 processus, 1 435 ms | 408 Mio, 18 processus, 834 ms |

- **Un navigateur par page coûte environ 85 Mio et 7 processus par page.** Un contexte isolé coûte **environ 20 Mio par
  page**, sur un socle d'environ 175 Mio. Le socle revient à 176-179 Mio quand les contextes sont fermés : un contexte
  fermé ne laisse rien.
- Ouvrir une page dans un contexte est près de deux fois plus rapide que lancer un navigateur.
- Un contexte isolé a ses propres cookies, son stockage et son cache, comme un profil neuf : c'est ce que le témoin
  attend de son navigateur à lui.

## Trois formes

### A. Un navigateur par témoin (aujourd'hui)

Isolement total, et aucun plantage ne touche un autre témoin. Mais 106 lancements par suite, et la mémoire d'autant de
navigateurs complets que de fils de test, sans borne entre suites.

### B. Un navigateur par suite, un contexte par témoin

Le binaire de test lance un navigateur à la première demande, et chaque témoin y ouvre un contexte isolé et sa page,
puis les ferme.

- **Ce que ça économise** : un lancement par suite au lieu de 106. En mémoire, environ 175 Mio, plus 20 Mio par page
  ouverte, au lieu de 85 Mio à 930 Mio par page selon le navigateur. Le temps d'ouvrir une page est à peu près divisé
  par deux.
- **Ce que ça risque** : un plantage du navigateur fait tomber toutes les pages ouvertes à cet instant. Le pilote doit
  le voir (le tube fermé), relancer un navigateur, et rejouer les seuls témoins qui avaient une page ouverte, en les
  nommant. Un témoin qui laisse un contexte ouvert le laisse à la suite : la fermeture doit être dans un `Drop`.
- **Ce qui ne change pas** : les suites lancées en même temps restent indépendantes, et rien ne borne leur somme.

### C. Un service de navigateur permanent sur la machine

Un Chromium sans tête lancé une fois, comme le démon `sccache` ou les services d'embarquement, que chaque témoin
« notifie à la volée » : il s'y connecte, ouvre un contexte isolé et sa page, puis les ferme.

- **Ce qu'il apporte de plus que B** :
  - **la borne est à lui** : le service tient une file des pages ouvertes et en borne le nombre pour toute la machine.
    C'est lui qui empêche plusieurs suites de la noyer, au lieu de le subir ;
  - plus aucun lancement par suite : le socle de 175 Mio est payé une fois pour toutes ;
  - **un plantage ne touche qu'une plage de témoins**, ceux qui avaient une page ouverte à cet instant. Le service
    journalise l'heure du plantage et les témoins en vol, se relance, et seuls ceux-là sont rejoués, chacun nommé dans
    le résumé de leur suite. Un rouge sans plantage du service reste un vrai rouge.
- **Ce qu'il exige** :
  - **l'accès** : le port DevTools donne la main entière sur le navigateur à tout processus local. Il n'écoute que sur
    `127.0.0.1`, jamais derrière un CORS ouvert, et passe par un petit relais qui exige un jeton, lu dans un fichier
    lisible par le seul utilisateur. Le relais tient aussi la file et le journal des plantages. C'est la leçon des bancs
    navigateur de lucivy (un onglet qui exécute du JS posté sur localhost, avec `Access-Control-Allow-Origin: *`) ;
  - **l'isolement** : un contexte par témoin, jamais une page partagée. Deux témoins ne se volent ni cookie, ni
    stockage, ni file ;
  - **le repli** : si le service n'est pas là, le témoin lance son navigateur à lui (la forme A) et le dit en une
    ligne. Une absence de service n'est jamais un rouge ;
  - **une version fixe** : le service sert une version de Chromium, et un témoin doit pouvoir lire laquelle. Un
    navigateur mis à jour en plein jour ne doit pas changer une passe en cours.
- **Pour le pousseur** : ses passes ne lancent plus de navigateurs. Elles partagent la borne de la machine avec les
  sessions : une passe attend sa place dans la file au lieu de pousser la machine à échanger. La borne doit être lue
  dans une table (la machine, la mémoire libre), pas écrite dans le code.
- **Pour la tablette** : le même service, avec une borne plus basse, puisque c'est un poste à écran. Il ne doit pas
  tourner quand personne ne joue de témoin : il démarre à la première demande, par une socket systemd comme l'hôte, et
  s'arrête après un temps d'inactivité.

## Ce que je recommande

**Faire B, puis C, par la même couture.** Les deux formes posent la même question au pilote : « une page dans un
contexte isolé ». Seule change la source du navigateur, celui de la suite ou celui du service. Le premier lot pose
cette couture et la forme B, qui apporte l'essentiel de la mémoire à l'intérieur d'une suite sans aucun démon. Le
service vient ensuite, branché sur la même couture, pour borner la machine entière.

Indépendamment, **préférer `chrome-headless-shell` à `chromium` quand il est là** : le Chromium complet porte des
processus qu'un témoin sans tête n'utilise pas. Il faudra mesurer la différence sur une suite, et vérifier que tous les
témoins restent verts, avant de changer l'ordre.

## Le découpage en lots

1. **N0, le navigateur le plus léger d'abord** : `CANDIDATS` essaie `chrome-headless-shell` (de Playwright ou du
   `PATH`) avant `chromium`. Témoin : le choix lit l'ordre déclaré, et la suite entière reste verte sous chacun.
   Mesure : la mémoire d'une suite, avant et après.
2. **N1, la couture et la forme B** : le pilote obtient une page par une source (`Source::Suite` : un navigateur par
   binaire de test, lancé à la première demande) et l'ouvre dans un contexte isolé fermé par `Drop`. Témoins :
   - deux témoins en même temps ne voient pas les cookies l'un de l'autre ;
   - un contexte fermé ne laisse aucune page ;
   - un navigateur tué en plein témoin est relancé, et seuls les témoins en vol sont rejoués, chacun nommé.
3. **N2, le service** : un démon `rag3weaver-navigateur`, sur `127.0.0.1` derrière un relais à jeton, avec sa file
   bornée par une table, son journal des plantages, sa socket systemd et son arrêt à l'inactivité ; la source
   `Source::Service` du pilote, et le repli sur A en le disant. Témoins :
   - sans service, un témoin passe par son navigateur et le dit, sans rouge ;
   - un appel sans jeton est refusé ;
   - la borne de la file tient quand deux suites demandent plus de pages qu'elle n'en permet ;
   - un plantage du service ne rejoue que les témoins en vol.
4. **N3, le pousseur et la tablette** : le pousseur utilise le service quand il est là ; la tablette a sa borne à elle.

Le pilote est porté par la session qui l'a écrit, et il est en travail sur `app.js` : N0 et N1 se font avec elle, après
ce correctif, pour ne pas croiser ses changements.

## Les limites de cette étude

- Le comparatif des contextes est mesuré avec `chrome-headless-shell` et une petite page, pas avec le Chromium complet
  des témoins ni la page de l'IDE.
- Dans la mesure de la suite entière, les processus de rendu sont sous-comptés (ils vivent moins que l'intervalle) :
  l'empreinte d'une page vient de la sonde d'un témoin.
- Le lien entre les navigateurs et le défaut d'`app.js` reste une piste : cette étude montre la pression qu'ils
  mettent sur la mémoire, pas qu'elle cause ce défaut.
