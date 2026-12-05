# Le format de connecteur de rag3weaver : note de conception

5 décembre 2026, session t0w3r-main, avec archi. Demande de Lucie : **un adaptateur est un gabarit**, et un connecteur
est un **graphe déclaré de nœuds génériques du dataflow**. Tout est déclaratif, sauf les secrets eux-mêmes. Le seul Rust
est fait des nœuds génériques, écrits une fois, et du coffre. Le format appartient à rag3weaver : t0w3r (Cloudflare,
Cloud Run), nect4r (fournisseurs de modèles, MCP) et les backends déclarés s'en servent tous. Cette note remplace la
partie « trait d'adaptateur » de [`02-la-declaration-v2-et-les-adaptateurs.md`](02-la-declaration-v2-et-les-adaptateurs.md).
La déclaration v2 et son schéma restent tels quels. Rien n'est codé avant que Lucie ait lu cette note.

## Trois niveaux

| Niveau | Ce que c'est | Où |
|---|---|---|
| **Type** | la fiche d'un fournisseur : identité, catégorie, capacités, variables d'instance (type, secret, défaut, obligatoire), recettes d'authentification nommées, genres de ressources, opérations | `templates/connectors/<nom>/connector.json`, une opération par fiche-outil `operations/<op>.mmd` ; la copie de la personne sous `<config>/templates/connectors/<nom>/` remplace la livrée |
| **Instance** | un compte branché : ses variables, la référence de ses jetons, les backends permis | `<config>/connectors/instances/<type>-<nom>.json`. Il ne contient **jamais** un secret, un jeton ou une valeur de coffre : seulement des poignées. Les jetons sont au coffre, jamais copiés. L'instance n'est créée qu'au retour de l'autorisation, pour qu'il n'en reste pas d'orpheline |
| **Rattachement** | qui s'en sert, avec des surcharges qui peuvent couper une opération | le manifeste du backend : `"connectors": {"dns": "cloudflare:luciform"}`. **Un rattachement donne des droits**, il se déclare donc avec le « oui » d'une personne, par une carte, la première fois. Ce oui est gardé dans l'instance (`allowed_backends`), comme les racines accordées. Un backend absent de cette liste, par exemple créé par un agent, est refusé en le disant |

## La fiche d'un type

- **Les capacités déclarées** : elles grisent ou allument les actions de la console et les menus `show_menu`/`act`. Un
  menu de genre `connector` a un resolver `connector_instance` qui rend l'état de l'instance (`connected`, `expired`,
  `revoked`, `error`), et chaque action nomme l'outil d'une opération.
- **Les genres de ressources** (`dns_record`, `pages_project`, `pages_domain`…) portent chacun leurs opérations
  (`list`, `read`, `create`, `update`, `delete`), la **clé d'identité** qui sert au diff, les champs ignorés au diff,
  et la correspondance entre les champs de la déclaration et ceux de l'API, dans les deux sens.
- **Les limites** sont déclarées, jamais codées : débit, délai par opération, idempotence. Une écriture n'est rejouée
  qu'avec une clé d'idempotence ; une opération longue devient une tâche.
- **Rien d'exécutable dans une fiche.** Les transformations passent par un vocabulaire borné de fonctions nommées,
  enregistrées une fois dans le moteur, et un nom inconnu est refusé. Un champ nouveau du format est optionnel et
  laisse l'existant identique à l'octet.

## Les nœuds génériques, le seul Rust

- **`HttpRequestNode`** prend une méthode, un chemin templaté par les variables d'instance et les arguments, des
  en-têtes, un corps **JSON**, une correspondance des champs, une condition de succès, une pagination déclarée (URL
  suivante, curseur), des reprises et un délai.
  - Il passe par **`ureq`** : aucun second client HTTP.
  - **Sa garde de destination** a trois couches, et chacune ne peut que restreindre :
    - les adresses locales et du réseau local sont refusées, comme dans `fetch` (`src/daemon_host/web_fetch.rs`) ;
    - la **liste blanche de la fiche** est faite d'hôtes déclarés, en https seulement (`hosts: ["api.cloudflare.com"]`,
      ou un motif `*.run.app`). Elle est contrôlée **après** le templating, pour qu'une variable ou un argument ne
      puisse pas déplacer la requête ailleurs ;
    - la **politique de la personne** (`network.deny_hosts` du manifeste ou de l'hôte, à part de `teammate.fetch`).
    Les redirections sont bornées et ne sortent jamais de la liste blanche. Il n'y a jamais de cookie.
  - **Sa nature à vide est `Effect("network")`, lecture comprise.** Un jeu à vide ne touche jamais le réseau : il ne part
    pas avec des identifiants, ne consomme pas de débit, et ne déclenche pas un rafraîchissement qui écrirait au coffre.
    Le plan à blanc d'infra n'est **pas** un jeu à vide : c'est le vrai jeu d'un graphe qui ne fait que lire, sous la
    capacité `network`, suivi de `DiffNode`. C'est l'application qui exige l'accord.
  - Il n'entre dans un outil que sous une **capacité `network`** de la `ToolPolicy` et un `allowed_nodes` qui l'ouvre,
    jamais dans `BASE_NODES`. Chaque fiche passe `check_tool_graph` avant le dépôt.
- **`AuthNode(scheme = none | bearer | api_key | basic | headers | oauth2)`** est un choix fermé, et un schéma inconnu
  est refusé avec la liste.
  - Il résout ses secrets **côté hôte**, au dernier moment, par une poignée `secret://…`. Ni l'agent ni le front ne
    voient la valeur, et la sortie est relue par la règle des fenêtres.
  - **Un secret n'entre que par `AuthNode`**, jamais dans un chemin, une requête ou un corps templaté, d'où il
    ressortirait dans un journal, une erreur ou une redirection. Une poignée `secret://` citée ailleurs qu'à
    `AuthNode` est refusée au chargement de la fiche.
  - `AuthNode` est `Effect("network")` dès qu'il peut rafraîchir.
  - **OAuth 2**, pour quelques fournisseurs connus d'abord (Google, GitHub, Microsoft, Slack), une fiche chacun : URL
    d'autorisation, d'échange et de révocation, portées, PKCE et un état signé à usage unique.
  - Le **rafraîchissement est dans le premier périmètre**. Il se fait de façon proactive avant l'expiration
    (planifiée), et à la demande sur un 401, **sous verrou** (un seul à la fois par instance). Il garde le nouveau
    jeton de rafraîchissement au coffre quand le fournisseur en rend un, et l'ancien est invalidé. S'il échoue,
    l'instance passe en « erreur, reconnecter ».
  - La déconnexion révoque le jeton chez le fournisseur.
  - L'usage (appels, erreurs, rafraîchissements) est compté.
- **`DiffNode`** compare l'état voulu à l'état lu, par la clé d'identité et sans les champs ignorés. Il rend les
  changements (ajouté, modifié, retiré), chacun avec son avant, et une empreinte.

C'est tout. Un cas qu'une fiche ne sait pas dire devient une capacité de l'un de ces nœuds, jamais un
`if cloudflare`. Chaque `operations/<op>.mmd` passe `check_tool_graph` : chaque `%% param:` est câblé et finit par
` -- description`.

## Ce qui existe et que l'on reprend (relevé du 5 décembre, `origin/master` `f01a7e22e5`)

- **Aucun nœud du dataflow ne fait d'HTTP sortant.** L'HTTP vit en Rust, dans `fetch` (`src/daemon_host/web_fetch.rs`
  et sa politique `FetchPolicy`) et dans les clients des LLM, tous par `ureq`.
- Les **reprises** de `RetryPolicy` (`src/openai_llm.rs` : 429 et 5xx, recul exponentiel, gigue, horloge injectable)
  deviennent celles de `HttpRequestNode`.
- La **mise en cache, la marge avant expiration et l'invalidation sur un 401** de `gcp_auth.rs` (`TokenSource`), prouvées
  par `vertex_refresh_tests.rs`, sont le modèle du rafraîchissement d'`AuthNode`. Aucun magasin de jetons persistant
  n'existe encore : c'est le coffre.
- Les **sous-graphes** existent : `GraphNode` (`src/dataflow/graph_node.rs`). Les fiches-outils `.mmd` aussi :
  `%% tool:` et `%% param:`, dans `graph_tool.rs`.
- **`show_menu` et `act`** sont conçus (`docs/rag3weaver-archi/05-12-2026/05-show-menu-et-act.md`, lot en cours) et ne
  sont pas encore sur master : le genre `connector` s'y ajoutera.
- Les routes `/auth/` de l'hôte ne sont aujourd'hui qu'un préfixe laissé passer (`src/public_entry.rs`) : le retour
  d'autorisation OAuth 2 y prendra place.

## Comment t0w3r s'en sert

1. La déclaration v2 donne l'état voulu par genre de ressource. Un `dns` commun s'y ajoute, avec la zone et les
   enregistrements `name`, `type`, `content` et `ttl` ; `proxied`, propre à Cloudflare, va en extras.
2. **Le plan à blanc** est un graphe : les opérations `list` du connecteur (`HttpRequestNode` en lecture) passent par
   `DiffNode`. Il montre « CNAME nect4r → nect4r-landing.pages.dev : ajouté » et « luciformresearch.com A : 76.76.21.21
   → … : modifié », et il garde l'avant de chaque ligne.
3. **L'application** rejoue le graphe des opérations `create`, `update` et `delete`, seulement sous l'accord qui porte
   l'empreinte du plan, et après une relecture qui confirme que l'état n'a pas bougé.
4. **Le retour** est un plan vers l'avant gardé.

**Avant le coffre**, une source de poignées `secret://env/<NOM>` lit une variable de l'environnement du processus hôte,
comme le jeton Cloudflare que c7 a préparé. C'est la même forme, source en tête, qui disparaîtra quand `vault` existera.
Les noms lisibles par cette source sont **une liste blanche tenue par la personne** dans la configuration de l'hôte,
jamais par la fiche : une fiche, qui peut venir d'un agent, ne lit pas `ANTHROPIC_API_KEY`. Un nom hors de la liste est
refusé en le disant.

## Le premier périmètre, et les lots

Le premier périmètre se limite au transport JSON, à l'authentification aucune, bearer, clé d'API, basic ou en-têtes,
et à OAuth 2 avec rafraîchissement pour les fournisseurs connus. XML, formulaires, signatures et codecs viendront plus
tard, en champs optionnels.

| Lot | Ce qu'il livre | Témoins (rouges d'abord) |
|---|---|---|
| K1 | `HttpRequestNode` avec transport injecté, garde de destination en trois couches, capacité `network` ; un **connecteur jouet** (`toy-host`) et son faux | `a_toy_connector_lists_through_the_generic_node_without_any_rust_of_its_own`, `a_local_or_unlisted_destination_is_refused_after_templating`, `a_read_is_not_played_dry` |
| K2 | `AuthNode` sans OAuth ; la source `secret://env/…` et sa liste blanche ; le rattachement sous carte | `a_bearer_token_reaches_the_request_and_never_the_output`, `an_unknown_scheme_is_refused_with_the_list`, `a_secret_handle_outside_auth_is_refused_at_load`, `an_env_name_outside_the_hosts_list_is_refused`, `a_backend_not_allowed_by_the_instance_is_refused` |
| K3 | `DiffNode`, et les graphes plan et application avec l'empreinte | `a_plan_shows_added_changed_removed_with_their_before`, `apply_without_an_accord_for_this_fingerprint_changes_nothing` |
| K4 | la fiche **Cloudflare** (DNS) contre un faux enregistré | `cloudflare_dns_plans_through_the_same_nodes_as_the_toy`, `no_test_reaches_api_cloudflare_com` |
| K5 | **OAuth 2** et le rafraîchissement, contre un faux fournisseur | `an_expired_token_is_refreshed_and_the_call_replayed_once`, `two_concurrent_calls_refresh_once`, `a_failed_refresh_puts_the_instance_in_error_reconnect` |
| K6 | Cloudflare Pages et domaines personnalisés ; puis Cloud Run par sa fiche | les mêmes formes |
| K7 | le premier essai réel de Cloudflare, en lecture seule puis un changement, **chacun sur le oui de Lucie** | — |
