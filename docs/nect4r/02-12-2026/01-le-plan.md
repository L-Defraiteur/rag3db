# nect4r : le plan du premier produit vendable

2 décembre 2026, session embarquement, à la demande de ca pour Lucie. En tête : embarquement ; en second : arbre principal.

> *A nectar for you to retrieve. Every token, accounted for.*

## Ce que l'on vend d'abord

**nect4r** est une passerelle d'inférence. Elle offre **une adresse compatible OpenAI et Anthropic**, devant les modèles
que le client branche avec **ses propres clés de fournisseur**. Elle ajoute ce que les autres passerelles n'ont pas, ou
pas ensemble :
- **des clés par client**, chacune avec ses modèles permis et ses plafonds ;
- **l'usage et le coût de chaque appel**, au prix du jour, réservé avant l'appel et réglé après ;
- **des sessions facultatives** : un en-tête, et l'appel se range dans un fil qui porte son coût et sa durée ;
- **la trace de chaque appel**, requête, réponse et appels d'outils horodatés à l'événement, **cherchable**, par client
  et sous une rétention déclarée, **seulement si le client l'allume**.

**Hors du premier produit**, et dans cet ordre ensuite :
- les serveurs MCP derrière la passerelle ;
- la mémoire offerte en outils ;
- le repli d'un fournisseur sur l'autre et le cache de réponses ;
- les garde-fous ;
- la console de la maquette ;
- Stripe et la facturation en service ;
- l'IAM par groupes.

**Ce que le premier produit promet, et ce qu'il ne promet pas :**
- Il fonctionne **avec les clés du client** : nous ne revendons aucun accès à un modèle, et nous n'avons pas de GPU.
- Il s'installe chez le client, ou tourne chez nous pour lui.
- Il ne promet ni haute disponibilité ni montée en charge à des milliers d'appels simultanés. Le chiffre tenu, mesuré au
  lot 9, sera écrit sur la page.

**La comparaison** : Kong AI Gateway fait les clés, les limites et le journal, mais ses prix se déclarent à la main et il
n'a ni le coût par tâche ni une trace cherchable. LiteLLM Proxy fait la compatibilité et un compte des dépenses ; notre
écart, ce sont la trace cherchable, les sessions et les appels d'outils horodatés.

## Ce qui existe déjà

La passerelle est bâtie sur **rag3weaver** (le crate de ce dépôt), dont elle reprend quatre briques, citées ici pour
qu'on les retrouve. Si nect4r devient un dépôt à part, ces briques sont sa dépendance, et rien de nect4r ne remonte
dans rag3weaver.

| Brique | Où, dans rag3weaver | Ce qu'elle fait | Ce qui manque pour nect4r |
|---|---|---|---|
| **Sources de modèles** | `model_source.rs` (`ModelSource`, `connect_llm`), `llm.rs` (le trait `Llm`, `Turn`, `GenOptions`, `Usage`, `TokenSink`), `openai_llm.rs`, `anthropic_llm.rs`, `gcp_auth.rs` | déclarer un modèle (OpenAI-compatible, Vertex, Anthropic, llama-server local) et l'appeler en flux, avec l'usage du fournisseur, cache compris | la clé du fournisseur lue dans l'environnement du processus, jamais par client ; `generate` synchrone (un fil par appel) |
| **Le registre de dépense** | `usage_ledger.rs` (`Ledger`, `Prices`, `Tariff`, `Tokens`, `Caller`, `MeteredLlm`) | réserver avant l'appel, refuser au-delà du plafond, régler sur l'usage réel ; des faits datés, jamais un prix figé ; un fichier JSONL par mois, sous verrou | `Caller` sans client ni clé ; un seul plafond mensuel, ni par clé ni par session ; ni latence, ni statut, ni identifiant de requête dans une ligne |
| **Les prix** | `templates/prices.json` (livré), le fichier de l'utilisatrice par-dessus (`Prices::in_force`) | huit modèles, chacun avec sa source et sa date | le catalogue de LiteLLM ; les prix par fournisseur (`openai/…`), les paliers de contexte long |
| **Le plafond d'essai, la dépense par tâche** | `daemon_host/trial.rs`, `daemon_host/journal.rs` (`spent_since`, `task_spent`) | un plafond d'instance ; le coût d'une tâche, signé dans sa fin | les mêmes, par clé et par session |
| **La trace des appels** | `events.rs` (`CatalogEvent::LlmCall`), `daemon_host/journal_des_runs.rs`, le backend `memory` (`Turn`, plein texte et vecteurs, rétention) | l'appel de modèle de la boucle d'agent, avec la réponse, la réflexion et les appels d'outils ; des tours cherchables | rien pour un appel qui ne passe pas par la boucle ; ni coût, ni requête, ni index par client |
| **L'hôte HTTP** | `daemon_host.rs` (`tiny_http`, routeur JSON), `ide.rs` (un flux SSE) | un jeton local, des sessions en mémoire, des cellules `org` × `project` | aucune route `/v1` ; aucune clé par client ; un serveur bloquant |

**Deux conséquences :**
- **La traduction du fil existe à moitié.** On sait écrire un `Turn` en JSON OpenAI ou Anthropic (`request_body`) et lire
  leur flux SSE. Il manque **le sens inverse** : lire une requête entrante en `Turn`/`GenOptions`, et réécrire la réponse
  et son usage dans le format de l'appelant, en flux.
- **Le serveur est neuf.** L'hôte de rag3weaver sert l'IDE et les agents ; une passerelle ouverte sur Internet a besoin
  d'un serveur asynchrone. nect4r a donc **son propre binaire** : axum et tokio (MIT). Les appels de modèle synchrones y
  passent par `spawn_blocking`. Le passage des clients de fil à l'asynchrone, qui ne bloquerait plus un fil par appel,
  vient plus tard, si la mesure du lot 9 le demande.

## Le découpage

Chaque lot a son **témoin**, vu rouge avant le correctif. **Aucun témoin n'appelle un vrai fournisseur.** Ils parlent à
un faux modèle local qui rejoue des flux enregistrés, dans le format exact de chaque fournisseur. Le seul essai réel,
au lot 9, attend un budget de Lucie.

| Lot | Contenu | Témoin | À qui |
|---|---|---|---|
| **0. Le squelette** | le crate `nect4r/` (binaire et bibliothèque), sa configuration déclarée (`nect4r.json` : modèles, clients, réglages), `GET /health` ; README autonome | le binaire démarre sur un port libre, dit sa version et ses modèles ; une configuration invalide est refusée en nommant le champ | arbre principal (serveur), embarquement (configuration des modèles) |
| **1. OpenAI entrant** | `POST /v1/chat/completions`, avec ou sans flux : la requête lue en `Turn`/`GenOptions` (messages, outils, `tool_choice`, `response_format`, `max_tokens`, `stream`), la réponse réécrite (`choices`, `tool_calls`, `usage` avec `prompt_tokens_details.cached_tokens`), le flux en morceaux `chat.completion.chunk` ; `GET /v1/models` | des requêtes enregistrées du client officiel `openai`, rejouées : même réponse au caractère près sur le faux modèle, en flux et sans ; un appel d'outil va-et-vient | embarquement |
| **2. Anthropic entrant** | `POST /v1/messages`, avec ou sans flux (`message_start`, `content_block_delta`, `message_delta` avec `usage`), `system`, `tools`, `cache_control` transmis | même forme de témoin, avec les requêtes du client `anthropic` | embarquement |
| **3. Les clés des clients** | `Authorization: Bearer nk-…` ou `x-api-key` ; une clé appartient à un client et porte ses modèles permis ; gardée par son empreinte (jamais en clair), avec révocation et rotation ; 401 et 403 nommés | une clé inconnue, révoquée ou hors de ses modèles est refusée avant tout appel au modèle ; deux clés de deux clients ne voient jamais leurs usages croisés | arbre principal |
| **4. Les clés du fournisseur, par client** | la clé Gemini, Anthropic ou OpenAI du client, déclarée par lui, lue par `ModelSource` à l'appel au lieu de l'environnement du processus ; chiffrée au repos par une clé maîtresse | un client sans clé de fournisseur est refusé en le disant ; deux clients n'utilisent jamais la clé l'un de l'autre ; le fichier au repos ne contient aucune clé en clair | embarquement (résolution par client), arbre principal (stockage chiffré) |
| **5. L'usage et le coût par appel** | `Caller` gagne `client`, `key`, `request_id` ; une ligne de règlement gagne la latence, le statut et le modèle servi ; **les plafonds par clé** (monnaie par mois, jetons par minute), vérifiés **avant** l'appel avec la réservation, comme le plafond mensuel l'est déjà ; `GET /v1/usage` (par clé, jour, modèle, session) ; l'en-tête `x-nect4r-cost` sur chaque réponse | deux écrivains au bord du plafond d'une clé : un seul passe ; un appel coupé en plein flux se règle sur ce qui a été rendu ; le coût d'un appel égale celui que donne la table du jour | embarquement |
| **6. Les prix de LiteLLM** | une **copie du seul fichier** `model_prices_and_context_window.json`, à un commit précis, avec sa notice MIT et sa date, dans les gabarits ; un lecteur qui en tire nos `Tariff` (entrée, sortie, lecture et écriture en cache, paliers au-delà d'un contexte) ; l'ordre : **la copie de l'utilisatrice, puis notre table, puis LiteLLM** ; **la tâche hebdomadaire** qui récupère le fichier à un commit, calcule les écarts et **ouvre une demande de fusion** avec ce résumé, sans fusion automatique | un modèle absent de notre table prend le prix de LiteLLM ; notre table l'emporte ; le résumé des écarts entre deux copies enregistrées dit chaque prix changé, ajouté ou retiré | embarquement |
| **7. Les sessions** | l'en-tête `x-nect4r-session` : la session est créée à la volée pour la clé de l'appelant, l'appel s'y rattache ; elle porte son coût, sa durée, son fil ; un plafond par session au choix ; sans en-tête, rien ne change | trois appels dans une session : un coût et un fil ; une session d'une autre clé n'est jamais rejointe ; sans en-tête, l'usage est celui du lot 5 | arbre principal (l'en-tête, le magasin des sessions), embarquement (le coût et le fil) |
| **8. La trace cherchable** | pour un client qui l'allume : la requête, la réponse, l'usage, le coût et **chaque appel d'outil horodaté à l'événement** (l'instant du morceau de flux qui le porte, l'instant où son résultat revient dans la requête suivante, son numéro dans le tour et dans la session) ; écrits **hors du chemin de la réponse**, dans un backend rag3weaver par client (plein texte d'abord, sens ensuite), sous sa rétention ; `GET /v1/trace?q=…` | une trace éteinte n'écrit rien ; l'heure d'un appel d'outil est celle du flux même quand l'écriture est retardée ; une recherche ne rend jamais la trace d'un autre client ; la rétention efface au jour dit | embarquement |
| **9. L'essai, la mesure, la page** | un appel réel par fournisseur pris en charge, à budget fixé par Lucie ; la mesure de la charge tenue (appels simultanés, latence ajoutée par la passerelle) sur le faux modèle ; le README de vente | le coût mesuré de chaque appel réel égale celui du registre à l'arrondi près | embarquement, **au budget de Lucie** |

**L'ordre** : 0, 1, 3, 5 font le premier produit utilisable, qu'on peut montrer à un client. On le complète ensuite par
2, 4, 6, 7, 8, puis 9 pour le vendre.

## Ce qui est à qui

- **arbre principal** : le serveur et ses routes (le squelette, axum), l'authentification et les clés des clients
  (création, empreinte, rotation, révocation), le stockage chiffré des clés de fournisseur, l'en-tête et le magasin des
  sessions, plus tard l'IAM par groupes et les limites de débit par adresse.
- **embarquement** : tout ce qui touche au modèle et à l'argent. La traduction des formats OpenAI et Anthropic dans les
  deux sens, en flux ; la résolution de la source de modèle par client ; le registre (client, clé, plafonds par clé et
  par session, coût par appel) ; les prix de LiteLLM et leur tâche hebdomadaire ; la trace et ses horodatages ; l'essai
  réel et la mesure.
- **Le contrat entre les deux** : une requête authentifiée arrive à la couche du modèle avec un `Caller` complet (client,
  clé, session, identifiant de requête) et la source de modèle permise. La couche du modèle rend la réponse, son flux et
  son usage. Ni l'une ni l'autre ne lit l'état de l'autre.

## Les règles du chantier

- **Rien de payant sans budget de Lucie** : les témoins n'appellent que le faux modèle ; l'essai du lot 9 attend son
  montant écrit.
- **Les clés de l'utilisateur, jamais les nôtres** : aucune fonction ne suppose une clé de fournisseur à nous côté
  serveur.
- **Des dépendances sous licence permissive** (Apache, MIT, BSD) : axum, tokio et les crates de chiffrement de RustCrypto ;
  le fichier de LiteLLM est sous MIT, copié avec sa notice ; rien sous AGPL.
- **Un dépôt à part un jour** : le crate `nect4r/` n'importe de rag3weaver que les quatre briques citées, et sa
  documentation ne renvoie pas à ce dépôt. Si l'on veut le publier sans rag3weaver entier, on sortira d'abord ces briques
  dans un crate de modèles commun.

## Les questions ouvertes

- **Où vit le code** : `extension/nect4r/` à côté de rag3weaver (proposé), ou un dépôt à part dès le lot 0. À ca et Lucie.
- **Le nom** : les marques (classes 9 et 42) et le domaine sont à vérifier avant tout usage public (vision du
  30 novembre).
- **Le stockage du registre à plusieurs machines** : un JSONL sous verrou tient pour une instance ; plusieurs instances
  derrière un équilibreur demanderont une base. Ce n'est pas pour le premier produit.
