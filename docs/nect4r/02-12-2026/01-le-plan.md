# nect4r : le plan du premier produit vendable

2 décembre 2026, session embarquement, à la demande de ca pour Lucie ; **révisé le soir du même jour** avec les décisions de Lucie
relayées par ca (le dépôt à part, les deux étages, le vocabulaire des clés, les langues, la console). En tête : embarquement.

> *A nectar for you to retrieve. Every token, accounted for.*

## Ce que l'on vend d'abord

**nect4r** est une passerelle d'inférence. Elle offre **une adresse compatible OpenAI et Anthropic**, devant les modèles
que le client branche avec **ses propres clés de fournisseur**. Elle ajoute ce que les autres passerelles n'ont pas, ou
pas ensemble :
- **des clés par client**, chacune avec ses modèles permis et ses plafonds ;
- **l'usage et le coût de chaque appel**, au prix du jour, réservé avant l'appel et réglé après ;
- **des sessions facultatives** : un en-tête, et l'appel se range dans un fil qui porte son coût et sa durée ;
- **la trace de chaque appel**, requête, réponse et appels d'outils horodatés à l'événement, **cherchable**, par client
  et sous une rétention déclarée, **seulement si le client l'allume** ;
- **la revente** : un tenant (notre client) émet des clés à ses propres clients, leur vend des crédits sur son catalogue,
  et lit leur usage à part du sien ;
- **une console**, d'après la maquette (`design/console/` du dépôt nect4r), en anglais et en français.

**Hors du premier produit**, et dans cet ordre ensuite :
- les serveurs MCP derrière la passerelle ;
- la mémoire offerte en outils ;
- le repli d'un fournisseur sur l'autre et le cache de réponses ;
- les garde-fous ;
- Stripe et la facturation en service ;
- l'IAM par groupes.

**Ce que le premier produit promet, et ce qu'il ne promet pas :**
- Il fonctionne **avec les clés du client** : nous ne revendons aucun accès à un modèle, et nous n'avons pas de GPU.
- Il s'installe chez le client, ou tourne chez nous pour lui.
- Il ne promet ni haute disponibilité ni montée en charge à des milliers d'appels simultanés. Le chiffre tenu, mesuré au
  lot 10, sera écrit sur la page.

**La comparaison** : Kong AI Gateway fait les clés, les limites et le journal, mais ses prix se déclarent à la main et il
n'a ni le coût par tâche ni une trace cherchable. LiteLLM Proxy fait la compatibilité et un compte des dépenses ; notre
écart, ce sont la trace cherchable, les sessions et les appels d'outils horodatés.

## Ce qui existe déjà

La passerelle est bâtie sur **rag3weaver** (le crate de ce dépôt), dont elle reprend quatre briques, citées ici pour
qu'on les retrouve. Si nect4r devient un dépôt à part, ces briques sont sa dépendance, et rien de nect4r ne remonte
dans rag3weaver. **C'est le cas depuis le 2 décembre** : nect4r vit dans son dépôt (voir plus bas).

| Brique | Où, dans rag3weaver | Ce qu'elle fait | Ce qui manque pour nect4r |
|---|---|---|---|
| **Sources de modèles** | `model_source.rs` (`ModelSource`, `connect_llm`), `llm.rs` (le trait `Llm`, `Turn`, `GenOptions`, `Usage`, `TokenSink`), `openai_llm.rs`, `anthropic_llm.rs`, `gcp_auth.rs` | déclarer un modèle (OpenAI-compatible, Vertex, Anthropic, llama-server local) et l'appeler en flux, avec l'usage du fournisseur, cache compris | la clé du fournisseur lue dans l'environnement du processus, jamais par client ; `generate` synchrone (un fil par appel) |
| **Le registre de dépense** | `usage_ledger.rs` (`Ledger`, `Prices`, `Tariff`, `Tokens`, `Caller`, `MeteredLlm`) | réserver avant l'appel, refuser au-delà du plafond, régler sur l'usage réel ; des faits datés, jamais un prix figé ; un fichier JSONL par mois, sous verrou | `Caller` sans client ni clé ; un seul plafond mensuel, ni par clé ni par session ; ni latence, ni statut, ni identifiant de requête dans une ligne |
| **Les prix** | `templates/prices.json` (livré), le fichier de l'utilisatrice par-dessus (`Prices::in_force`) | huit modèles, chacun avec sa source et sa date | le catalogue de LiteLLM ; les prix par fournisseur (`openai/…`), les paliers de contexte long |
| **Le plafond d'essai, la dépense par tâche** | `daemon_host/trial.rs`, `daemon_host/journal.rs` (`spent_since`, `task_spent`) | un plafond d'instance ; le coût d'une tâche, signé dans sa fin | les mêmes, par clé et par session |
| **La trace des appels** | `events.rs` (`CatalogEvent::LlmCall`), `daemon_host/journal_des_runs.rs`, le backend `memory` (`Turn`, plein texte et vecteurs, rétention) | l'appel de modèle de la boucle d'agent, avec la réponse, la réflexion et les appels d'outils ; des tours cherchables | rien pour un appel qui ne passe pas par la boucle ; ni coût, ni requête, ni index par client |
| **L'hôte HTTP** | `daemon_host.rs` (`tiny_http`, routeur JSON), `ide.rs` (un flux SSE) | un jeton local, des sessions en mémoire, des cellules `org` × `project` | aucune route `/v1` ; aucune clé par client ; un serveur bloquant |

**Deux conséquences :**
- **La traduction du fil existait à moitié.** On savait écrire un `Turn` en JSON OpenAI ou Anthropic (`request_body`) et
  lire leur flux SSE. Le sens inverse pour OpenAI est fait au lot 1 (`nect4r::wire::openai`) ; Anthropic suit au lot 2.
- **Le serveur est neuf.** L'hôte de rag3weaver sert l'IDE et les agents ; une passerelle ouverte sur Internet a besoin
  d'un serveur asynchrone. nect4r a donc **son propre binaire** : axum et tokio (MIT). Les appels de modèle synchrones y
  passent par `spawn_blocking`. Le passage des clients de fil à l'asynchrone, qui ne bloquerait plus un fil par appel,
  vient plus tard, si la mesure du lot 10 le demande.

## Où vit le code

**Dans un dépôt à part, privé : `L-Defraiteur/nect4r`** (décision de Lucie, 2 décembre). Il dépend de rag3weaver par git
(`package = "rag3weaver"`, `rev` épinglé, sans fonctionnalité par défaut, avec `openai-llm` et `anthropic-llm`).
Déplacer le `rev` est une PR à part. Pour développer contre un rag3weaver local, un `[patch]` dans un
`.cargo/config.toml` ignoré par git.

- `main` est toujours vert : tout passe par une PR, fusionnée avec la CI verte, sans force push.
- `gh` seulement depuis luciepc (compte L-Defraiteur). Identité git : l'adresse personnelle de Lucie, jamais la
  professionnelle. Aucune mention d'IA dans les commits ni les PR.
- Les bâtis et les tests à luciepc, sous `poste cpu`, chaque session avec son target ; chaque session a son worktree,
  sous `~/git_workspaces/<session>/<date>-<lot>`, tiré du clone de luciepc.
- **Fait** : le premier commit de `main` (`80c8a62`, le squelette, la CI, la maquette) ; la **PR 1, le lot 1**, fusionnée
  (`7cf7bee`).

## nect4r sert d'abord à nous-mêmes

Décision de Lucie (2 décembre, par c7) : **la ruche, le site et nos démos sont le premier tenant de nect4r**, et chaque
client de la ruche est un client de ce tenant. Ses appels de modèles passent par nect4r ; ses crédits, sa recharge et sa
page de consommation simplifiée dans la ruche viennent des routes de nect4r. C'est le même chemin que celui que nous
vendons aux revendeurs, sans aucune exception dans le code.

Le modèle de prix de la ruche : (1) la ruche (construire, base persistante incluse, interroger) = abonnement +
consommation des modèles ; (2) l'accès API externe = un supplément, avec une clé d'essai gratuite très bornée ; (3) la
revente à ses propres clients = nect4r pour lui, avec la commission.

Ce que cela demande, accepté par c7 :
1. **L'étage opérateur** : une commande `nect4r tenant create --name …`, qui crée un tenant et rend sa première Admin key
   une seule fois (plus tard par une clé d'opérateur qu'aucun tenant ne voit). Aucun tenant n'est câblé en dur ; le
   tenant « Luciform Research » est un tenant comme un autre, sur un plan « interne » à 0 €. `bootstrap_admin` reste
   pour le serveur local. Un lot à part, avant le premier serveur réel.
2. **`external_id` sur `Account`**, avec une création idempotente `PUT /v1/accounts/by-external/{external_id}` : un
   utilisateur de la ruche a un seul compte nect4r, même quand la ruche réessaie (lot 3).
3. **Une Customer key par client de la ruche**, créée par la ruche avec son Admin key, côté serveur ; et les routes
   **`GET /v1/me`** (le montant du mois, le solde, la jauge, l'état de la recharge) et **`GET /v1/me/usage`** (le
   détail), lues par la Customer key sur elle-même (lots 5 et 6). **Une Service key ne lit jamais l'usage des
   clients** : les deux portées restent séparées.
4. **`NewKey` gagne `expires_at`, les modèles permis et des limites propres** (crédit plafonné, débit) : la clé d'essai
   gratuite est une Customer key sur un plan « essai », à petit crédit, qui expire (lots 3 et 5).
5. **Les plans à abonnement** : un prix mensuel et des crédits inclus, versés par un rendez-vous par compte (lot 6).
   L'abonnement est encaissé par la ruche (Stripe plus tard) ; nect4r tient les crédits.
6. **La revente par un client de la ruche** : il devient son propre tenant (une identité à part, la commission de 4 %),
   relié à son compte de la ruche par `external_id`.
7. **nect4r devient le chemin critique de la ruche** : un service supervisé et redémarré, son journal d'usage sur
   disque. **Décision ouverte, posée à Lucie** : la ruche garde-t-elle un repli direct vers le fournisseur quand nect4r
   ne répond pas ? **Proposition : non**, pour que l'usage ne soit jamais perdu ni payé deux fois.

**L'ordre** qui branche la ruche au plus tôt : le lot 3 (bases, clés stockées, `external_id`, les champs de
`NewKey`), le lot 5 (journal d'usage, plafonds, `/v1/me`), l'étage opérateur, puis le lot 6 (crédits, plans,
recharges).

## Les principes

- **Le chemin chaud n'attend jamais une base.** Recevoir une requête, appeler le fournisseur et rendre son flux ne
  lisent que la mémoire. Une base lente ou fermée ne bloque ni ne fait échouer un appel.
- **L'usage n'est jamais perdu ; la trace peut déborder, en le disant.** La réservation et le règlement d'un appel (le
  plafond se réserve au pire cas avant l'appel) vont à un **journal local en ajout seul**, `fsync` groupé, rattrapé par
  la base après coup. La trace s'écrit en arrière-plan ; quand sa file déborde, les lignes perdues sont comptées et dites.
- **Tout s'allume, rien n'est allumé.** Chaque fonction est éteinte par défaut et s'allume par client, par clé ou par
  requête ; jamais de trace pour un client qui ne l'a pas allumée ; une rétention déclarée.
- **Les appels d'outils sont horodatés à l'événement** (l'instant du morceau de flux qui les porte).
- **L'isolement se prouve.** On n'expose jamais l'hôte rag3weaver au tenant (ni ses outils, ni ses graphes, ni un
  langage de requête) : seulement des **routes nect4r spécialisées**, documentées et versionnées. **Aucune route ne prend
  un chemin de base ni un identifiant de tenant venu de la requête : le tenant est celui de la clé authentifiée.** La
  poignée de base d'un tenant ne s'obtient que depuis un `Caller` authentifié (`TenantDb::for_caller`), et un compte se
  résout dans le cache du seul tenant de l'appelant. Témoin, rouge d'abord : la clé du tenant A qui demande un client du
  tenant B reçoit un 404, et la base de B n'a pas été ouverte.

## Le vocabulaire (Lucie), dans l'API, la console, les docs et les codes d'erreur

- **Admin key** (clé d'administration) : gère les clients du tenant, leurs crédits, son catalogue et ses clés ; **jamais
  un appel de modèle**.
- **Service key** (clé de service) : les appels du tenant lui-même, payés par lui.
- **Customer key** (clé client) : émise par le tenant pour un client final, débitée sur les crédits de ce client.
- **Deux compteurs, jamais mélangés** : « Your usage / Votre usage » et « Your customers' usage / L'usage de vos
  clients ». La phrase de la console : « Deux compteurs, jamais mélangés. Votre usage : ce que vous dépensez vous-même.
  L'usage de vos clients : ce que vos clients dépensent sur leurs crédits, et que vous encaissez. »
- La portée vient de la clé seule ; un refus porte le code stable `insufficient_scope`.

Dans le code (lot 1) : `Caller { tenant, account, key, key_kind, session, task, agent, request_id }`, `KeyKind { Admin,
Service, Customer }`, `may_call_models()`, `may_administer()`.

## Les données : deux étages de bases

Comme les deux étages de facturation (nous facturons le tenant ; le tenant facture ses clients) :
- **notre base cœur** : les tenants, leurs clés de tenant, leur plan chez nous, ce qu'ils nous doivent, nos factures ;
  **à part**, nos bases d'usage (l'argent) et d'événements produit ;
- **une base par tenant** : ses propres clients, leurs crédits, leurs sessions, son catalogue, ses recharges, sa trace ;
  et, s'il ne prend pas Stripe, **son propre système d'achat**, branché sur notre API (« crédite tel client de 50 € ») ou
  appelé par un webhook. Le tenant interroge sa base par les routes du tenant : « les crédits de tel client à moi »,
  « ses sessions du mois ».

L'isolement est total ; effacer un tenant, c'est effacer sa base ; notre argent ne se mélange jamais au sien.

**Le chemin chaud et les bases à la demande** : les soldes et les clés de tous les clients de tous les tenants restent
**en mémoire** (chargés au démarrage, tenus par les événements). Le débit d'un appel va au journal local du tenant. La
base d'un tenant ne s'ouvre que pour rattraper ce journal, par lots, hors du chemin chaud, et pour répondre à son API ;
elle se referme à l'inactivité. Un appel écrit donc à deux étages : notre usage, et le débit de son client.

**Les données forment des backends rag3weaver déclarés** (`Tenant`, `Account`, `Key`, `Plan`, `CreditPack`,
`UsageEvent`, `Invoice`…), nect4r seul écrivain, ouverts en bibliothèque (`PreparedBackend::load`, `open_on_disk`,
`mount_reactions`). Le cache en mémoire est tenu par les `CatalogEvent`, puis `get_many`. Les règles métier sont des
réactions et des graphes déclarés.

**Mesures avant de figer** (lot 3, à luciepc, sous `poste cpu` et `POSTE_MEM_MAX=16G`, jamais jusqu'à épuiser la
machine, jamais sur les services en place) :
- la taille d'une base vide, l'ouverture à froid d'une base bien fermée, la mémoire tenue par une base ouverte, combien
  tiennent ouvertes ensemble, le rattrapage d'un journal de 10 000 débits ;
- la mémoire du cache des soldes et des clés et son chargement au démarrage, par paliers (jusqu'à 1 M de clients sur
  1 000 tenants), arrêtés au plafond ; au-delà, **extrapolé**, et la page dit jusqu'où c'est mesuré et d'où c'est
  extrapolé.

La sonde est `tests/sonde_bases_par_tenant.rs` (rag3weaver, worktree de mesure à luciepc). **Première passe en
ordinaire, non exclusive** (décision de c7, le poste étant tenu par une passe lourde sans fin annoncée) : ses
**durées sont indicatives**. Elle est refaite en exclusif avant qu'un chiffre serve à une décision de capacité.

**Ce qu'elle a dit** (2 décembre, luciepc, lib `2589c50f6`, passe ordinaire ; la source est
`sonde_bases_par_tenant.rs`, à côté de cette page) :

| Mesure | Résultat |
|---|---|
| Une base vide | 3,2 Mio sur disque ; ouverte à froid en 50 à 210 ms selon la charge du poste |
| Une base de 1 000 comptes | 13,8 Mio ; ouverte à froid en 50 à 220 ms selon la charge ; ses 1 000 soldes lus en ~1 ms |
| Le rattrapage de 10 000 débits, par lots de 500 | 2,6 à 11,8 s selon la charge (850 à 3 800 débits par seconde) ; la base passe à 27,6 Mio |
| La mémoire d'une base ouverte | **~87 Mio**, mesurée jusqu'à 113 bases ouvertes (le plafond de 10 Gio de la sonde) ; inchangée avec un tampon du moteur de 16 Mio |
| Le cache des soldes et des clés | ~100 octets par client : 7 Mio pour 100 000, 113 Mio pour 1 million, **949 Mio pour 10 millions**, bâti en 3,1 s |
| L'instantané des soldes | 10 millions : 267 Mio sur disque, écrit et relu en ~0,5 s |

Mesuré jusqu'à 10 millions de clients pour le cache, et 113 bases ouvertes ; au-delà, **extrapolé**, à peu près
linéaire : 100 millions de clients tiendraient ~10 Gio, ce qui demandera de partager le cache entre machines.

**Ce que cela fixe au lot 3** :
- **le chemin chaud n'ouvre jamais une base** (50 à 220 ms) : il lit le cache, comme prévu ;
- **tout en mémoire tient** pour les soldes et les clés, jusqu'à des millions de clients sur une machine ;
- **la conception reste une base par tenant** (Lucie : « il faut étudier plutôt qu'écarter ce qu'on voulait »). Les
  87 Mio d'une base ouverte sont **un défaut à trouver et corriger**, pas une contrainte de conception : son contenu ne
  pèse que 13,8 Mio. L'étude, composant par composant (le moteur, l'extension, le plein texte, l'écrivain), est ouverte
  avec les sessions lucivy et cœur c++ jusqu'à ce que la cause soit nommée ;
- **en attendant, provisoirement**, un nombre borné de bases ouvertes sert de cache (les moins récemment servies se
  ferment), réglable, 32 par défaut (~2,8 Gio). Il est lié au ticket ci-dessous, et n'est pas la forme cible ;
- deux tickets ouverts dans rag3db : la mémoire d'une base ouverte, sans rapport avec son contenu (`docs/embarquement/tickets/2026-12-02-une-base-ouverte-tient-environ-87-mio-quel-que-soit-son-tampon.md`),
  et le service d'embarquement exigé d'un backend qui n'embarque rien (`…-un-backend-qui-n-embarque-rien-doit-declarer-un-service-d-embarquement.md`).

## La facturation

- **Un trait `Billing`**, à deux étages : une implémentation locale et déclarée maintenant (crédits, plans, factures en
  base) ; **Stripe et Stripe Connect plus tard**. Aucune clé Stripe dans le code ni le dépôt.
- **Comptes imbriqués** : nous → un tenant → les clients du tenant. Le catalogue du tenant, des crédits, la recharge
  automatique, la coupure à zéro, **une commission de 4 %**.
- **Trois façons pour le tenant d'encaisser ses clients** : Stripe Connect ; son propre système, par notre API ou un
  webhook ; le virement.
- **La facture d'un compte** est un rendez-vous par compte (session recherche, « graphes planifiés ») : à minuit de son
  jour de facturation, dans son fuseau (`Account.timezone`, hérité du tenant) ; un 31 tombe au dernier jour des mois
  courts ; un seul calcul par tick sur tous les comptes ; la proratisation dans notre graphe.
- **Les recharges** : la recharge sur seuil est une **réaction** au débit qui franchit le seuil, hors du chemin chaud,
  pas un rendez-vous ; un balayage de rattrapage horaire (rendez-vous par compte à intervalle, filtré sur les comptes
  sous leur seuil, par une comparaison champ contre champ) reprend un événement perdu ; la recharge de plan passe par
  le jour du mois de chaque compte.
- **La jauge d'un client** (`Credits.granted_micro`) : le solde juste après le dernier ajout de crédits, quel qu'il soit
  (recharge automatique ou de plan, ajout manuel, achat par l'API du tenant) ; elle ne dépasse jamais 100 %.
- **La monnaie** : `Money` (session G) : `{"minor":…, "currency":"EUR"}`, une échelle par champ, `Money::rescale`. En
  attendant, des **micro-unités entières avec leur devise**, jamais un flottant pour un montant.

## Les langues, la console, les événements produit

- **Deux langues livrées, l'anglais par défaut, le français complet.** Aucun texte visible en dur : un catalogue
  déclaré, `locales/en.json` (la référence) et `locales/fr.json`, clés stables ; une clé manquante retombe sur l'anglais
  et le journal le dit ; un témoin vérifie que les deux fichiers ont les mêmes clés. La langue se choisit par personne,
  puis par compte, puis par `Accept-Language`. Les dates, nombres et montants suivent la langue et le fuseau du compte.
- **Les erreurs de l'API** ont la forme d'OpenAI, avec un **`code` stable** (`unsupported_parameter`,
  `insufficient_scope`, `key_revoked`, `credits_exhausted`…) en plus du message traduit.
- **La console** : React, shadcn et lucide (la pile de l'IDE de la ruche), Vite et vitest ; npm, versions épinglées,
  verrou commité ; licences MIT, Apache, BSD, ISC, et OFL pour les polices. **Rien vers un tiers, même en
  développement** : les polices viennent de Fontsource 5.3.0 (Bricolage Grotesque, IBM Plex Sans et Mono), copiées dans
  le build et servies par nect4r, avec leur licence ; aucun appel à Google Fonts, qui envoie l'adresse de chaque
  visiteur à Google. La référence est la maquette (`design/console/`, version 6 ; ca la tient à jour). La console bâtit
  sur une API simulée d'après un contrat écrit (`api/openapi.yaml`), puis se branche aux lots 3 et 5.
- **Les événements produit** : une seule fonction `product_event(name, props)` ; les noms sont un `enum` fermé ; les
  propriétés, des types fermés (nombres, booléens, valeurs écrites dans le code), jamais une chaîne libre, donc jamais
  un courriel ni un texte de requête ; **éteints jusqu'au consentement** (un bandeau de la console) ; la destination est
  un trait : d'abord un journal local, plus tard PostHog, à terme les événements de t0w3r.

## Le découpage

Chaque lot a son **témoin**, vu rouge avant le correctif. **Aucun témoin n'appelle un vrai fournisseur** : ils parlent à
des corps enregistrés ou à un faux modèle local. Le seul essai réel, au lot 10, attend un budget de Lucie.

| Lot | Contenu | À qui | État |
|---|---|---|---|
| **0. Le serveur** | axum et tokio, port 7960 ; l'authentification qui remplit `Caller` ; `src/i18n.rs` et `locales/` ; `src/product_events.rs` ; la route de la console | arbre principal | **fusionné** (PR 6 ; les clés et l'authentification 3a, PR 8 et 9 ; la session de console 3b) |
| **1. OpenAI entrant** | `wire::openai` : la requête lue, la réponse entière ou en flux, les refus nommés avec leur code ; `Caller` et `KeyKind` | embarquement | **fusionné** (PR 1 ; la route, PR 11) |
| **2. Anthropic entrant** | `wire::anthropic` et la route `POST /v1/messages`, avec ou sans flux ; `GET /v1/models` (nect4r-2) | embarquement | **le format fusionné** (PR 23) ; la route en PR |
| **3. Le backend déclaré, le cache, les clés** | les deux étages de bases, le cache en mémoire, les trois sortes de clés (empreinte, révocation, rotation), les routes du tenant, l'isolement prouvé ; les mesures ci-dessus | embarquement |  **contrat Directory/NewKey et admission des politiques fusionnés (nect4r PR38)** ; backend persistant/contexte tenant et routes3d restent à raccorder ([rapport](../../embarquement/02-12-2026/03-nect4r-key-directory-qualified.md)) |
| **4. Les clés de fournisseur** | la clé du tenant, lue par `ModelSource` à l'appel, chiffrée au repos | embarquement | |
| **5. L'usage et les plafonds** | le journal local, les deux compteurs, les plafonds par clé et par compte (monnaie par mois, jetons par minute), réservés avant l'appel ; `GET /v1/usage` ; `x-nect4r-cost` | embarquement | |
| **6. La facturation** | le trait `Billing` local, les crédits, les recharges, les factures par rendez-vous | embarquement | |
| **7. Les prix de LiteLLM** | la copie du seul fichier (MIT), lue en `rag3weaver::usage_ledger::Tariff` ; l'ordre : la copie de l'utilisatrice, notre table, LiteLLM ; la tâche hebdomadaire (éteinte par défaut) qui ouvre une PR des écarts, jamais de fusion automatique | nect4r-2 | **fusionné** (PR 10) ; les paliers de contexte long dans rag3weaver, en file |
| **8. Les sessions** | `x-nect4r-session`, créée à la volée ; son coût, sa durée, son fil ; un plafond par session | nect4r-2 | **la partie pure fusionnée** (PR 21) ; le magasin et la route après 3 et 5 |
| **9. La trace cherchable** | pour un client qui l'allume, hors du chemin de la réponse, dans la base du tenant, sous sa rétention ; `GET /v1/trace?q=…` | embarquement | |
| **10. L'essai, la mesure, la page** | un appel réel par fournisseur, au budget de Lucie ; la charge tenue ; le README de vente | embarquement | au budget de Lucie |
| **La console** | la coque, puis les écrans de la maquette | nect4r-main | en cours |

**Le format de l'événement d'usage** (posé dans `nect4r::usage`, PR 18) : `request_id`, `at`, `tenant`, `account`, `key`,
`key_kind`, `ledger` (`own` | `customers`), `session`, `task`, `agent`, `provider`, `model`, `upstream_model`, les jetons
(entrée, sortie, cache, raisonnement), `cost_micro` et `currency`, `price_source`, `status`, `error_code`, `latency_ms`,
`ttft_ms`.

## Ce qui manque à rag3weaver, et qui s'en charge

| Manque | Qui |
|---|---|
| Les graphes planifiés (rendez-vous, rendez-vous par compte) | recherche |
| `Money` | G (optimiseur) |
| La surcharge de configuration par tenant | tty |
| Les secrets chiffrés | mémoire |
| Le registre gagne tenant, compte et `request_id` | embarquement, avec le lot 5 |
| Le moteur publié en artefact pour la CI de nect4r | embarquement, avec G |
| Les paliers de contexte long dans `Tariff` | nect4r-2, par un lot de rag3db |
| Un compteur atomique | plus tard |

En attendant : des micro-unités avec leur devise, et la révision optimiste.

## Les règles du chantier

- **Rien de payant sans budget de Lucie** : les témoins n'appellent rien de réel ; l'essai du lot 10 attend son montant
  écrit. La tâche hebdomadaire des prix tient dans le quota gratuit de GitHub Actions, à signaler si cela change.
- **Les clés de l'utilisateur, jamais les nôtres** : aucune fonction ne suppose une clé de fournisseur à nous.
- **Des dépendances sous licence permissive** (Apache, MIT, BSD, ISC ; OFL pour les polices) ; le fichier de LiteLLM est
  copié seul, avec sa notice ; rien sous AGPL ; rien qui envoie des données à un tiers.

## Les questions ouvertes

- **Le nom** : les marques (classes 9 et 42) et le domaine sont à vérifier avant tout usage public (vision du
  30 novembre).
- **Plusieurs instances** derrière un équilibreur : le journal local et le cache en mémoire tiennent pour une instance ;
  à plusieurs, il faudra partager les soldes. Pas pour le premier produit.

## Le point du 5 décembre (reprise après la pause, et le travail de Codex)

**Décisions** (Lucie, par c7) :
- **La devise** : une devise par tenant, choisie à sa création ; tout ce qui lui appartient dans cette devise (clés,
  limites, crédits, plafonds, catalogue) ; le coût du fournisseur converti par un taux déclaré, avec sa source et sa
  date sur chaque événement d'usage (lot 6). Aucune conversion implicite.
- **La capsule du moteur pour la CI** : un asset de release du dépôt privé nect4r (`engine-sdk-2589c50f6b`), jamais
  d'un dépôt public. La CI vérifie l'archive et son manifeste par leurs SHA256, tenus en constantes, avant de les ouvrir.
- **bge-m3, une seule tête** : pas de second graphe régénéré sans la sortie dense, pour moins de 1 % d'un appel. La
  règle tient sous la forme qui compte : rien d'inutile n'est extrait ni renvoyé (le dense n'est ni extrait ni
  rapatrié pour une demande creuse).
- **Les fusions** dans nect4r se font en local, sous l'adresse personnelle ; celles de l'API de GitHub portaient
  l'adresse professionnelle (ticketé par lucivy et arbre principal).

**Fait** :
- **Lot 3** : le contrat `Directory`/`NewKey` (PR 38) puis **le magasin persistant** (base cœur, une base par tenant,
  `external_id`, services) et **la CI native** (PR 54, `812fbe1`) : 137 tests natifs verts sur le runner, première
  exécution hors de luciepc.
- **Lot 5** : `UsageEvent` (PR 18), le journal local en ajout seul par tenant (nect4r-2, PR 52), **le registre
  d'usage** (réservation au pire cas, règlement, plafonds de clé et de service, rien d'inventé avant le chargement :
  PR 55). Restent le branchement dans les deux routes (5c) et la relecture du journal au démarrage (5d).
- **Lot 2** : le format Anthropic et sa route (PR 23, 31).

**La mémoire d'une base de tenant (~79 Mio ouverte) : la cause est nommée.** Un backend de deux entités crée 13 tables
(11 de nœuds, 2 de relations) ; chaque table de nœuds vide tenait ~5,25 Mio d'index de clé primaire (256 sous-index,
une page de stockage local chacun, une page de PIP par tableau sur disque, et un calcul d'adresse en modulo au lieu
d'un quotient), plus ~19 Mio de file d'éviction du moteur. hotfixs corrige les deux (file sur master à `a40c05111d` ;
les index dans le lot `pk-index-empty-table-memory`, sous 1 Mio par table vide). Attendu : ~79 → ~12 Mio par base,
à mesurer sur la lib épinglée avant de relever le plafond provisoire de bases ouvertes. Ticket ouvert pour rag3weaver :
une entité sans plein texte crée quand même ses tables de morceaux
(`docs/embarquement/tickets/2026-12-05-une-entite-sans-plein-texte-cree-quand-meme-ses-tables-de-morceaux.md`).

**À venir** : la mesure f16 de bge-m3 sur un service d'essai (card0, la nuit, après la passe de 2 h), le passage du
7879 en f16 seulement après elle et le mot de c7 ; le lot 5c/5d ; l'étage opérateur ; le lot 6.
