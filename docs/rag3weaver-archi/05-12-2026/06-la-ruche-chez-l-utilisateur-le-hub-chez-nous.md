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
- **Ce que le hub ne voit jamais** (la passerelle d'inférence et l'embarquement de nect4r sont à part, § 6) : le code et les fichiers au repos, les secrets et les clés (le coffre ne sort pas de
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
    2. **le modèle d'embarquement**, à trois valeurs (correction de Lucie, 5 décembre 2026) :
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
  - **Ce qui sort de la machine, dit honnêtement.** Pour être indexé, le texte du code part à l'embarquement : chez
    nous par défaut, chez le fournisseur de la clé de l'organisation, ou nulle part avec un modèle local. **nect4r voit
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

## 7. Le partage des index d'une organisation

*Demande de Lucie, 5 décembre 2026, relayée par c7 : ne pas réembarquer dix fois le même code, ni consommer dix fois le
quota, quand dix personnes d'une organisation travaillent sur le même dépôt. C'est un lot à part (P1), **conception
d'abord**, avec recherche : l'index par dépôt et les vues par worktree existent déjà.*

- **L'identité d'un dépôt**, stable d'une machine à l'autre : l'URL distante normalisée (schéma, hôte, chemin, sans
  `.git` ni identifiants) **et** le hash du commit racine. L'une sans l'autre ne suffit pas : un dépôt peut n'avoir
  pas de distante, et deux forks partagent leur racine. Le hub tient un **registre des dépôts de l'organisation** (« ce
  dépôt est déjà connu de votre équipe »). Déclarer un dépôt n'est pas une preuve qu'on le possède : les droits (plus
  bas) n'en reçoivent que des vecteurs de morceaux dont la machine a déjà le texte.
- **Le partage, voie (a) d'abord : un cache d'embarquement adressé par le contenu**, par organisation, derrière notre
  nect4r.
  - **Sa clé** : l'empreinte du texte du morceau, **plus** le modèle (fournisseur, nom, version, dimensions) **et** les
    réglages de la découpe. Sans eux, deux machines qui découpent autrement recevraient les vecteurs l'une de l'autre.
    Le module `shared_text` fait déjà cet adressage par empreinte de texte, sur une seule base : la clé du cache le
    prolonge.
  - **Son chemin** : avant d'embarquer un lot, la machine envoie les empreintes et reçoit les vecteurs connus ; elle
    n'envoie le texte que des morceaux neufs, et **seul le neuf compte au quota**. Le même chemin sert d'un worktree à
    l'autre, et d'une branche à l'autre.
  - **Ce qu'il ne couvre pas** : les vecteurs d'un modèle local à la machine (ils dépendent de son matériel, voir
    `embedder_check`), et le plein texte, qui se bâtit sur la machine et ne coûte rien au quota.
- **La voie (b)**, le partage de l'index bâti lui-même (un instantané à un commit, puis des deltas), est plus lourde :
  le format de la base, les versions du moteur, les générations. Elle vient après la mesure de (a), si (a) ne suffit
  pas.
- **La promesse change, et la note le dit.** « nect4r ne garde que la mesure » (§ 6) ne vaut plus pour une organisation
  qui active le cache : il garde des **vecteurs dérivés de son code**. **Un vecteur n'est pas anonyme** : des attaques
  par inversion en retrouvent une partie du texte. Le cache est donc :
  - un **réglage déclaré de l'organisation**, dit clairement à l'admin (activé par défaut ou non : question posée à
    Lucie) ;
  - **chiffré** par une clé propre à l'organisation (le chiffrement par enveloppe du coffre) ;
  - **jamais partagé entre organisations**, et effacé avec l'organisation, ou quand l'admin le vide ;
  - mesuré comme le reste.
- **Les droits** : une entrée du cache porte le dépôt qui l'a créée. Seuls les membres de l'organisation qui ont déclaré
  ce dépôt reçoivent ses vecteurs, et seulement pour les empreintes qu'ils envoient, c'est-à-dire pour du texte qu'ils
  ont déjà. Le cache ne répond jamais « ce morceau existe » à une autre organisation.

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
| P1 | **conception d'abord** avec recherche : l'identité d'un dépôt et le registre de l'organisation, le cache d'embarquement adressé par le contenu (voie a), ses droits et son réglage ; la voie (b) seulement si (a) ne suffit pas | I1 |

**Ce qui est réutilisé** : les backends déclarés et leurs routes, `public_entry` (l'entrée publique du hub), la crate de
comptes, la feature `postgres`, `ring`, le filtre des secrets, `model_source` et le registre d'usage, le format de
connecteur, l'IDE React, `rag3weaver tty`, l'hôte par socket systemd.

**Ce qui reste à Lucie** : les plans et leurs prix ; le passage de chaque interrupteur. Tranché le 5 décembre : rien
sans licence (§ 3).
