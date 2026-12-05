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
- **Ce que le hub ne voit jamais** : le code et les fichiers au repos, les secrets et les clés (le coffre ne sort pas de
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

- **Par défaut, l'organisation règle l'inférence une fois** (précision de Lucie, 5 décembre 2026) ; « chacun son
  inférence sur sa machine » n'est qu'un mode, que l'organisation permet ou non à ses membres (une valeur déclarée).
  - **Un coffre minimal dans la ruche**, la brique du trousseau de t0w3r, sans passer par t0w3r : l'admin y entre les
    clés d'API de l'organisation. Une clé n'est jamais montrée après sa saisie ; elle se remplace ou se retire.
  - **Trois emplacements de modèles déclarés**, chacun « fournisseur + modèle + poignée de clé », sur les déclarations
    de modèle qui existent (`model_source`) :
    1. **le grand modèle** des agents ;
    2. **le modèle d'embarquement**, pour que l'embarquement ne se paie pas chez nous ;
    3. **le petit modèle rapide** : le classifieur du mode automatique et les tâches légères (titres, résumés), avec
       un repli déclaré sur le grand modèle s'il est vide.
  - **Un préréglage « une clé remplit les trois »**, pour qu'une organisation commence en un geste.
  - **L'index est lié à son modèle d'embarquement** : en changer, c'est réindexer. L'IDE le dit **avant**, avec
    l'estimation (`estimate` : fichiers, durée, coût), et rien ne change sans l'accord.
  - **Comment les clés de l'organisation servent les machines des membres** : la question est posée à Lucie.
    - **(a) Distribuées chiffrées aux machines.** Le hub ou le coffre les porte, chaque machine les reçoit pour sa
      licence. C'est simple pour l'inférence, mais une clé vit alors sur chaque machine, et une révocation se court
      après.
    - **(b) Jamais sur les machines** (recommandation de c7). Les machines appellent nect4r en « Bring your keys » :
      nect4r tient les clés de l'organisation, mesure par personne et par ticket, et applique les plafonds. Une clé ne
      sort pas de chez nous, et elle se révoque en un point. **La conséquence à dire avant de choisir** : avec (b),
      les invites passent par nect4r, et, si l'emplacement d'embarquement est servi ainsi, **le texte du code
      embarqué aussi**. Cela contredit « le hub ne voit jamais le code » (§ 4) pour nect4r. Je proposerais donc (b)
      pour le grand et le petit modèle, et pour l'embarquement le choix déclaré entre nect4r et **un modèle
      d'embarquement local à la machine** (le service d'embarquement existe), la valeur par défaut étant à trancher.
  - **Le mode « ses propres clés »**, s'il est permis : la clé au coffre local de la machine, comme avant.
  - Dans tous les cas, quand nect4r voit les invites, l'IDE le dit à la personne.
- **Stripe** est un **connecteur**, au format de t0w3r-main (`templates/connectors/stripe/`) : session de paiement,
  portail client, et les webhooks comme route déclarée du hub, à la signature vérifiée. Un webhook change un
  `Entitlement` ; le hub émet la licence suivante. L'interrupteur `payments` choisit l'instance du connecteur (test ou
  réel).

## 7. Les lots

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
| I1 | le coffre minimal de l'organisation, les trois emplacements de modèles et leur préréglage ; puis la variante que Lucie choisit pour servir les machines | H2 |
| H4 | le hub sur Cloud Run et PostgreSQL, avant d'inviter quelqu'un | H1-H3 |

**Ce qui est réutilisé** : les backends déclarés et leurs routes, `public_entry` (l'entrée publique du hub), la crate de
comptes, la feature `postgres`, `ring`, le filtre des secrets, `model_source` et le registre d'usage, le format de
connecteur, l'IDE React, `rag3weaver tty`, l'hôte par socket systemd.

**Ce qui reste à Lucie** : les plans et leurs prix ; le passage de chaque interrupteur. Tranché le 5 décembre : rien
sans licence (§ 3).
