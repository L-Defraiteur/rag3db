# La ruche chez l'utilisateur, le hub chez nous : la note d'architecture

*5 décembre 2026, archi. Étape 2 du [plan d'ouverture](https://claude.ai/artifact/R1XWgXMDPmBcpnuVkhEKfV) validé par
Lucie. Avant tout code : ce que chaque partie fait, ce qui passe entre elles, ce qui ne passe jamais, et les lots. Les
maquettes du parcours accompagnent cette note et sont validées avec elle.*

## Le principe

La ruche tourne chez l'utilisateur : agents, code, index, mémoire, coffre, inférence. Chez nous tourne un **hub** sans
état lourd, qui tient les comptes, les plans, les licences, les machines et le relais. **La machine appelle le hub ; rien
n'entre chez l'utilisateur.** Tout se construit derrière trois interrupteurs déclarés, que la configuration du hub tient
(`switches`) et que ses routes lisent :

| Interrupteur | Valeurs |
|---|---|
| `signups` | `closed`, `invite`, `open` |
| `payments` | `test`, `live` |
| `relay` | `off`, `lucie`, `all` |

## 1. Le hub, un backend déclaré

Le hub est un backend rag3weaver comme un autre, et non une application à part : un manifeste
(`templates/backends/hub/backend.json`), des entités, des routes déclarées (`routes.rs` : une adresse mène à un outil
déclaré), et l'authentification de `rag3weaver-accounts` (OIDC Google, PKCE, sessions ; lot de t0w3r-2).

| Entité | Ce qu'elle porte |
|---|---|
| `Account` | une personne : identité OIDC, courriel, date de suppression demandée |
| `Organization` | le titulaire du plan ; un compte seul a son organisation personnelle |
| `Seat` | le lien compte ↔ organisation, avec son rôle (`owner`, `member`) |
| `Plan` | un plan déclaré : sièges, fonctions ouvertes, prix Stripe (par environnement test ou réel) |
| `Entitlement` | ce qu'une organisation a payé, tenu à jour par Stripe |
| `Machine` | une machine reliée : nom, organisation, empreinte de son jeton, clé publique de relais, dernier signe |
| `License` | la dernière licence émise pour une machine (pour la révoquer, la dater) |
| `Invitation` | un lien d'entrée, à usage unique, avec son organisation et son échéance |

Le stockage est celui des backends : rag3db à luciepc pour les essais (par tunnel), **PostgreSQL** sur Cloud Run ensuite
(la feature `postgres` existe, avec `PostgresConnection` et son `SearchBackend`). Rien d'autre n'est gardé : ni code, ni
fil, ni secret.

## 2. La liaison d'une machine : `rag3weaver login`

Par le **code d'appareil** (RFC 8628), sans port ouvert ni copie de jeton à la main :

1. `rag3weaver login`, ou le bouton de l'application, demande un code au hub (`POST /device/code`). La machine reçoit
   un `device_code` (secret, gardé en mémoire) et un `user_code` court (`WXYZ-1234`). Elle les affiche avec l'adresse
   de confirmation, et ouvre le navigateur sur `…/device?code=WXYZ-1234` (ou par le lien `rag3weaver://`, qui ne porte
   jamais que le `user_code`).
2. Dans le navigateur, la personne connectée confirme : quelle machine, quelle organisation. La page montre aussi
   l'empreinte de la clé de relais que la machine a envoyée avec sa demande (pour le relais, § 4).
3. La machine interroge `POST /device/token` à l'intervalle donné, et reçoit, une seule fois, **un jeton de machine** :
   256 bits aléatoires, opaques. Le hub n'en garde que l'empreinte.
4. La machine range le jeton dans son **coffre local** : le trousseau du système (Secret Service sous Linux, Keychain,
   DPAPI), ou à défaut un fichier `0600` sous la configuration de l'hôte. Il n'apparaît dans aucun journal ; le filtre
   des secrets (`templates/secrets/patterns.json`) reçoit son préfixe (`r3m_`).

**Ce que ce jeton permet, et rien d'autre** : demander sa licence, ouvrir le relais, envoyer un signe de vie (version,
heure). Il ne permet ni de lire le compte, ni de gérer l'organisation. Il se **révoque** depuis la liste des machines ;
la licence suivante est alors refusée et le relais coupé.

## 3. La licence

Un jeton signé par le hub, en **Ed25519** (`ring`, déjà une dépendance), vérifié **hors ligne** par la machine avec les
clés publiques du hub embarquées dans le binaire (une liste `kid → clé`, pour pouvoir tourner la clé).

- **Son contenu** : machine, organisation, plan, sièges, fonctions ouvertes, `iat`, `exp` (14 jours), `grace` (14 jours
  de plus).
- **Son renouvellement** : chaque jour quand la machine est en ligne, et à chaque changement de droits (Stripe).
- **Hors ligne**, la ruche marche jusqu'à `exp`, puis avertit jusqu'à la fin de la grâce.
- **Après la grâce, rien n'est détruit, rien n'est fermé en lecture** : le code, la mémoire, les tickets et les fils se
  lisent, s'exportent et se ferment comme avant ; les agents en cours finissent leur pas. Ce qui s'arrête : **lancer de
  nouvelles tâches d'agent** au-delà de ce que permet la ruche sans licence, et le relais. La personne voit pourquoi et
  comment reprendre, dans l'IDE et le terminal.
- **Sans licence, rien** (décision de Lucie, 5 décembre 2026) : pas de mode gratuit. Sans plan actif, l'application
  invite à choisir un plan (« Choisis ton plan ») et ne lance aucune tâche ; la personne garde la lecture de ses propres
  données. **Ce que permet la ruche sans licence est une valeur déclarée** de la configuration du hub, portée dans la
  licence (`unlicensed: {}` aujourd'hui), pour pouvoir offrir un essai ou un « Solo » plus tard sans code.

## 4. Le relais

Pour voir et piloter ses machines depuis un navigateur ou un téléphone, sans rien ouvrir chez soi.

- La machine ouvre une **connexion sortante persistante** (WebSocket sur TLS) vers le hub, avec son jeton. Le hub y
  joint les sessions de navigateur d'un membre de l'organisation de la machine, et seulement elles.
- **Ce qui y passe** : les événements du fil (ceux du bus qui nourrissent déjà `/ide/flux`), et les appels de l'IDE
  (`/ide/call`), c'est-à-dire ce que l'IDE local échange déjà avec l'hôte. Rien d'autre : pas de shell distant, pas de
  fichier hors de ce que l'IDE montre.
- **Ce que le hub ne voit jamais** (la passerelle d'inférence, l'embarquement de nect4r et le service d'index sont à part, §§ 6 et 7) : le code et les fichiers au repos, les secrets et les clés (le coffre ne sort pas de
  la machine), les jetons des connecteurs. **Ce qu'il voit** dans la première forme : le contenu qui transite, en
  mémoire, jamais écrit.
- **Le chiffrement de bout en bout**, à étudier en deuxième temps : la machine a une paire de clés X25519, dont la
  personne a confirmé l'empreinte au moment de la liaison (§ 2). Le navigateur chiffre pour cette clé, et le hub ne
  relaie que des octets opaques. Le point dur est la clé côté navigateur (par appareil, confirmée de la même façon).
  Tant que l'étude n'est pas faite, l'interrupteur reste à `lucie`.

## 5. L'application de bureau (Tauri)

- **La vue** : la vue web du système (WebKitGTK sous Linux, WKWebView, WebView2) charge **l'IDE servi par le serveur
  local** (`http://127.0.0.1:<port>/ide`, avec son jeton local), exactement comme un navigateur. Un seul chemin de code
  pour l'IDE, dans le navigateur, dans l'application et derrière le relais.
- **Le serveur** : `rag3weaver-backend` lancé en **processus compagnon** (sidecar de Tauri), en une seule instance. Sous
  Linux, l'unité systemd `--user` existante (l'hôte par la socket systemd) le tient quand elle est installée.
- **L'icône de barre** garde les agents en marche, fenêtre fermée ; la cloche des tickets devient des notifications du
  bureau.
- **Les mises à jour signées** : le système de mise à jour de Tauri, artefacts signés, clé de signature hors des postes
  de travail. Linux d'abord (AppImage et `.deb`), puis macOS et Windows.
- **Le lien `rag3weaver://`** ouvre l'application sur la liaison d'une machine.
- **L'essai avant de figer** : l'IDE sous WebKitGTK à luciepc, par `tauri dev` sur l'IDE local. On vérifie le flux
  (`/ide/flux`), les éditeurs, le presse-papiers, le glisser-déposer d'images, les polices et la tenue sur une heure.
  Puis on rejoue les témoins navigateur de l'IDE dans WebKitGTK (`tauri-driver`, WebDriver). Si un témoin rougit sans
  remède, on garde le navigateur système comme repli et on le dit.

## 6. L'inférence et le paiement

- **L'inférence, tranchée par Lucie le 5 décembre 2026.**
  - **Les clés de l'organisation vivent dans un mini-coffre en ligne, chez nous**, sur le code commun du trousseau de
    t0w3r : chiffrement par enveloppe, versions, `last4` affiché, écriture seule, journal d'accès. L'admin les gère
    depuis l'IDE.
  - **Une clé d'organisation ne descend jamais sur une machine.** Les appels faits avec elle passent par notre
    **passerelle**, à côté du coffre (le code de nect4r). Elle mesure par personne et par ticket, et applique les
    plafonds. La machine s'y présente par son jeton de machine (§ 2). Le ticket est déclaré par la machine : la mesure
    par ticket est un compte, pas une preuve.
  - **Trois emplacements de modèles** par organisation, chacun « fournisseur + modèle + poignée de clé du coffre » :
    1. **le grand modèle** des agents ;
    2. **le modèle d'embarquement**. **Pour l'instant, tout l'embarquement passe par nous** (Lucie, 5 décembre 2026,
       pour ne pas compliquer) : seule la première valeur ci-dessous est offerte ; les deux autres restent dans le
       format, non offertes. *Idée dormante, sans lot* : se servir du GPU des machines des développeurs (ce qui y
       passe ne compterait pas au quota), avec l'accord de l'admin de l'organisation (la machine est à l'employeur),
       pour le seul code de cette organisation, et la preuve que les vecteurs restent compatibles avec ceux de l'index
       hébergé. Les trois valeurs du format :
       - **le nôtre, par défaut, compris dans le forfait avec un quota** (simplification de Lucie, 5 décembre 2026) :
         un quota par siège et par mois, mis en commun dans l'organisation, plus une franchise d'indexation initiale par
         machine ; pas de prix à l'usage. Le quota et la franchise sont des **valeurs déclarées du plan**, portées dans
         la licence. Notre nect4r les mesure. Derrière lui tourne notre service d'embarquement, celui de luciepc par
         tunnel sécurisé, avec une borne de taille par requête, un service séparé et une **file équitable par
         organisation**, nos propres passes passant en priorité. Sa capacité, 5 à 6 clients avant tout GPU loué, est ce
         que la mesure d'embarquement chiffrera pour fixer le quota.
         **Au quota**, l'indexation du neuf se met en pause, la recherche continue sur ce qui est indexé, et rien n'est
         perdu. L'IDE le dit et donne les trois sorties : attendre le mois suivant, la clé de l'organisation, ou un
         modèle local ;
       - **la clé de l'organisation**, si elle en a mis une au mini-coffre ;
       - **un modèle local à la machine**, en option déclarée (le service d'embarquement existe).
       
       Avec le nôtre, **le texte du code transite chez nous** ; avec la clé de l'organisation, chez son fournisseur.
       L'IDE le dit clairement **avant la première indexation**, avec `estimate` (le volume prévu et sa part du
       quota), et rien ne part sans l'accord ;
    3. **le petit modèle rapide** : le classifieur du mode automatique, les titres et les résumés, avec un repli
       déclaré sur le grand modèle s'il est vide.
    
    Un préréglage « une clé remplit les trois » ; sans clé d'embarquement, c'est le nôtre qui sert.
  - **L'index est lié à son modèle d'embarquement** : en changer, c'est réindexer. L'IDE le dit **avant**, avec
    l'estimation (`estimate` : fichiers, durée, coût), et rien ne change sans l'accord.
  - **« Mes connexions », dans l'application de bureau** : la personne se connecte à un fournisseur ou entre ses clés
    personnelles. Elles ne servent **que pour ses propres tâches**, et vivent **sur sa machine, jamais à distance**
    (le coffre local, § 2). L'organisation déclare si ses membres peuvent s'en servir.
  - **La résolution d'un tour** : un ticket de l'organisation prend les modèles de l'organisation ; « mes trucs à
    moi » prend mes connexions personnelles, si l'organisation le permet. Le choix fait est montré sur le tour.
  - **« Se connecter à un fournisseur » est un connecteur** (le format de t0w3r-main), sans fournisseur promis. Les
    conditions de chaque fournisseur se vérifient avant tout code. Pour ChatGPT, la décision du 5 décembre de ne pas
    embarquer `siwc-proxy` tient.
  - **Ce qui sort de la machine, dit honnêtement.** Le texte du code des dépôts indexés est gardé chez nous, par le
    service d'index (§ 7), sauf pour qui choisit l'index local. Pour être embarqué, il va à notre nect4r par défaut,
    ou chez le fournisseur de la clé de l'organisation. **nect4r voit
    ce qu'on lui envoie à embarquer et n'en garde rien au-delà du traitement** : ni le texte ni les vecteurs, seulement
    la mesure (volume, organisation, personne, ticket). C'est un engagement à écrire dans ses conditions, et à tenir par
    un témoin qui vérifie qu'aucun contenu n'est écrit. Ensuite, **le modèle d'un agent voit les extraits de code que
    l'agent lit** : avec les clés de l'organisation,
    ces extraits passent par notre passerelle ; avec des clés personnelles, ils vont directement au fournisseur ; avec
    un modèle local, ils ne sortent pas. La passerelle ne garde pas le contenu des appels, seulement leur mesure.
    L'IDE dit à chaque personne qui reçoit ses invites.
  - **Sans réseau, ou si le hub est injoignable** : les modèles de l'organisation ne répondent pas, et le tour le dit ;
    les connexions personnelles et un modèle local continuent de marcher.
- **Stripe** est un **connecteur**, au format de t0w3r-main (`templates/connectors/stripe/`) : session de paiement,
  portail client, et les webhooks comme route déclarée du hub, à la signature vérifiée. Un webhook change un
  `Entitlement` ; le hub émet la licence suivante. L'interrupteur `payments` choisit l'instance du connecteur (test ou
  réel).

## 7. Un index par dépôt, hébergé chez nous

*Décision de Lucie, 5 décembre 2026, relayée par c7, prise en connaissance des conséquences : **un index unique par
dépôt d'une organisation, hébergé chez nous**, que les machines des développeurs **interrogent à distance**. Il n'y a
pas d'index complet sur chaque machine. Le stockage pourra se facturer au Go plus tard. Le lot P1 commence par la
conception, avec recherche et cœur. **L'index local reste une option déclarée** pour qui ne veut rien chez nous (un
Solo, une organisation qui s'héberge), sans être mis en avant.*

- **Un service d'index hébergé, distinct du hub.** Le hub reste sans état lourd. Le service tient une base par
  organisation, ou par dépôt : le moteur multibases de cœur (M1/M2) est fait pour cela, et la mesure d'embarquement
  donne 24 Mio par base à l'ouverture, environ 93 après écriture. Il tourne d'abord à luciepc. C'est lui le **seul
  écrivain** de chaque base, puisqu'une base rag3db a un écrivain. Les machines ne font que lui envoyer des contenus.
- **L'identité d'un dépôt et le registre de l'organisation restent** : l'URL distante normalisée **et** le hash du
  commit racine (l'un sans l'autre ne suffit pas). Un dépôt se déclare au hub une fois pour l'équipe.
- **Comment le code y arrive.** La machine d'un membre annonce un commit d'une branche suivie, avec la liste des
  empreintes de contenu de ses fichiers. Le service répond par celles qui lui manquent, et la machine n'envoie que
  celles-là : le texte, jamais les identifiants git ni la distante. Le dédoublonnement se fait par empreinte (le
  `shared_text` d'aujourd'hui), et le cache d'embarquement par empreinte sert à l'intérieur du service. Le service
  découpe, analyse (codeparsers) et embarque lui-même : le graphe du code se bâtit chez nous. Deux machines qui
  annoncent le même commit envoient chacune ce qui manque, une seule fois.
- **Le travail local non poussé, le point dur**, à concevoir avec recherche. Leur relecture du 5 décembre fixe les
  règles suivantes (`docs/recherche/05-12-2026/07-recherche-limitee-au-diff.md`). L'index hébergé porte des
  **commits** de branches suivies (les couches et les générations existent : `couches`, `generations`, `views`). Ce
  qu'un développeur n'a pas poussé, des changements non commités ou une branche à lui, passe par une **couche locale
  légère**, bâtie sur la machine à partir du seul diff. Le calcul « diff → plages » (`diff_ranges`) est le même que
  pour la recherche limitée au diff : une seule fonction.
  - **La base de la couche est le dernier commit indexé ancêtre de la tête**, pas le seul `merge-base`. Le service
    publie ses commits indexés par branche, et la machine choisit par `git merge-base --is-ancestor`.
  - **La requête hébergée est épinglée à ce commit**, par le rang de la vue (`ViewRequest {layer, rank}`), et non à la
    dernière génération. Sinon un collègue pousse, l'index avance, et le masque ne correspond plus. Le service garde
    donc des générations passées interrogeables, avec une rétention à mesurer.
  - **Le masque part avec la requête**, et le service l'applique **avant** son top-k
    (`MustNot(file_path IN [chemins changés])` dans `filter_condition`). Jamais de filtre après le top-k. Deux trous du
    moteur sont à fermer avant : un filtre incompilable n'est qu'un avertissement, et le balayage ignore
    `filter_condition`.
  - **La fusion se fait par les rangs** (RRF, `FuseResultsNode`), et non par les scores : le BM25 d'une couche de vingt
    fichiers n'a ni les IDF ni les longueurs du corpus hébergé. Sinon, la couche se note avec les statistiques du
    corpus hébergé, envoyées dans la réponse.
  - **Les vecteurs ne se comparent que d'un même modèle**, d'où l'exigence suivante : la couche locale s'embarque avec
    **le modèle de l'index hébergé**, et la réponse le dit. Par défaut, elle passe donc par notre nect4r, comme le
    reste (§ 6). Le code non poussé y transite, sans y être gardé, et la couche vit sur la machine. Un modèle local à
    la machine ne peut pas servir, puisque ses vecteurs ne se fusionnent pas avec ceux de l'index hébergé. Pour qui
    refuse même ce transit, la couche locale est en plein texte seul, et la réponse le dit.
  - **Les outils de graphe** (`usages`, `impact`, `callees`) **ne se composent pas par un masque** : les arêtes des
    fichiers hébergés non changés pointent par leur id vers les scopes d'un fichier changé. Les arêtes entre les deux
    bases se résolvent par le **nom qualifié du symbole**, et la réponse dit ce qui n'est pas résolu. C'est le point de
    conception le plus lourd de P1.
  - La pile des vues compose déjà une couche sur une autre dans une même base (`StackLayer.removed_files`,
    `removed_keys`) ; la version répartie la coupe en deux bases.
  - **Les seuils se fixent par des mesures** (recherche prend a, c et d) :
    - a. la taille réelle du travail non poussé. **Faite par recherche le 5 décembre** sur 398 worktrees (365 avec du
      travail), entre l'arbre de travail et le `merge-base` avec `origin/master` : 14 fichiers changés en médiane et 75
      au p90 ; 764 lignes ajoutées en médiane et 6 692 au p90 ; presque aucun fichier non suivi (nos agents commitent
      tout, un humain en aura davantage, et la couche doit les prendre). Le seuil de bascule vers une couche hébergée
      par personne se situe au-delà du p90, vers 100 à 200 fichiers ou 10 000 lignes ajoutées ; la mesure b le
      fixera. Au-delà d'une borne (un worktree hors de sa base, un `merge-base` très ancien), la couche refuse et dit
      de reposer la branche. Biais : beaucoup de ces worktrees sont des branches de lot déjà atterries ; c'est une
      bonne estimation d'« une branche à soi », moins bonne de « ce que j'ai tapé ce matin » ;
    - b. le coût de la couche locale, en temps et en mémoire, à la tablette et à luciepc ;
    - c. la latence, p50 et p95, de `search_code` hébergé, de la couche et de la fusion, par tailscale, à vide puis
      sous une ingestion ;
    - d. le rappel@10 sur les requêtes de banc : index local complet, hébergé avec couche et RRF, hébergé seul ;
    - e. la taille d'une génération par commit annoncé, pour chiffrer la rétention.
- **Les outils d'index deviennent des appels distants** : `search_code`, `usages`, `outline`, `impact`, `callees`
  interrogent le service avec le jeton de la machine, puis passent par la couche locale. Une réponse dit pour quel
  commit elle répond. Il faut une mise en cache et une mesure de latence.
  - **Hors ligne, ou le service injoignable, ces outils ne répondent plus, et ils le disent.** Les outils qui lisent
    les fichiers, eux, restent locaux et marchent toujours : `read_file`, `grep_files`, `list_files`, `glob`. L'agent
    continue donc à travailler, moins bien.
- **Les promesses changent, et la note le dit honnêtement.**
  - Le texte du code des dépôts indexés **est chez nous**.
  - Il est **chiffré au repos par organisation** (l'enveloppe du coffre). Mais le service le déchiffre en mémoire pour
    chercher et pour analyser : **le chiffrement au repos ne protège pas du service lui-même**, et il faut le dire.
  - Le cloisonnement entre organisations est strict : une base, ou un jeu de bases, par organisation, des clés
    séparées, et aucune requête ne traverse.
  - L'effacement se fait avec le dépôt ou l'organisation.
  - Tout cela s'écrit dans les conditions.
- **Les droits** : seuls les membres de l'organisation qui ont déclaré ce dépôt l'interrogent, par le jeton de leur
  machine. Le service vérifie l'adhésion et le dépôt à chaque requête, comme `act` revérifie à l'appel.
- **La mesure** : les Go stockés et les requêtes, par organisation, par le registre d'usage de nect4r. Ce sont des
  valeurs du plan, portées dans la licence.
- **La capacité** : le stockage et la charge de recherche de 5 à 6 organisations à luciepc. C'est à ajouter à la mesure
  d'embarquement, avec recherche pour la charge de requêtes (requêtes par seconde, latence au 95ᵉ centile, sous la
  charge d'une ingestion).

## 8. Les lots

| Lot | Ce qu'il livre | Dépend de |
|---|---|---|
| H0 | cette note et les maquettes du parcours, validées par Lucie | — |
| H1 | le hub déclaré : entités, routes, connexion par `rag3weaver-accounts`, invitations, interrupteur `signups`, liste des machines ; à luciepc sur rag3db | la crate de comptes |
| H2 | `rag3weaver login` par code d'appareil, le jeton de machine, le coffre local, la révocation | H1 |
| H3 | la licence signée, vérifiée hors ligne, la grâce, ce qui s'arrête et ce qui ne s'arrête jamais | H2 |
| T0 | **l'essai Tauri** (IDE sous WebKitGTK, témoins par WebDriver), en parallèle dès maintenant : il ne dépend de rien | — |
| T1 | l'application : sidecar, icône de barre, notifications, lien `rag3weaver://`, mises à jour signées ; Linux | T0, H2 |
| S1 | Stripe en mode test, comme connecteur ; webhooks → droits → licence | H3, connecteurs K1-K3 |
| R1 | le relais, interrupteur à `lucie` ; puis l'étude du chiffrement de bout en bout | H2 |
| I1 | le mini-coffre de l'organisation (le trousseau commun de t0w3r), la passerelle, les trois emplacements et leur préréglage, l'embarquement par notre nect4r par défaut (compris dans le forfait, quota par siège mis en commun et franchise initiale, valeurs du plan portées dans la licence ; pause de l'indexation au quota ; rien gardé) ; puis « Mes connexions » dans l'application | H2, H3, T1 |
| H4 | le hub sur Cloud Run et PostgreSQL, avant d'inviter quelqu'un | H1-H3 |
| P1 | **conception d'abord**, avec recherche et cœur : le service d'index hébergé (une base par organisation ou par dépôt, seul écrivain), l'envoi des contenus par empreinte, la couche locale du travail non poussé et son masque, les outils d'index en appels distants, le cloisonnement et le chiffrement, la mesure en Go et en requêtes, la capacité à luciepc ; l'index local en option déclarée | H2, I1 |

**Ce qui est réutilisé** : les backends déclarés et leurs routes, `public_entry` (l'entrée publique du hub), la crate de
comptes, la feature `postgres`, `ring`, le filtre des secrets, `model_source` et le registre d'usage, le format de
connecteur, l'IDE React, `rag3weaver tty`, l'hôte par socket systemd.

**Ce qui reste à Lucie** : les plans et leurs prix ; le passage de chaque interrupteur. Tranché le 5 décembre : rien
sans licence (§ 3).
