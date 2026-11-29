# Un protocole d'agent et ses adaptateurs (ACP)

- **État** : ouvert (28 novembre 2026, orchestration).
- **Gravité** : fonction neuve — l'IDE, le site et les graphes ne savent parler qu'à notre équipier.
- **Atteignable en service** : non (rien n'existe encore).
- **Touche rag3weaver** : oui (l'hôte, l'IDE, les nœuds agents).
- **Famille** : produit
- **Pour** : à attribuer par l'orchestration (l'hôte et l'IDE : rag3weaver archi et everything declarative).
- **Signalé par** : Lucie, 28 novembre 2026 : « de toute façon c'est à faire génériquement, pas uniquement pour Claude ;
  Claude Code doit implémenter un adaptateur ».

## Le besoin

Afficher nos propres interfaces (le chat de l'IDE, celui de notre petit site) pour tout agent de code, et faire de
chaque agent un nœud de nos graphes, que ce soit notre équipier, Claude Code, Codex, Gemini CLI, opencode ou un autre.
Chaque agent a son adaptateur ; l'interface et les graphes ne parlent qu'au protocole.

## Ne pas l'inventer : l'Agent Client Protocol

L'[ACP](https://zed.dev/acp) (Zed, depuis août 2025, avec Google pour Gemini CLI) est un protocole ouvert entre un
éditeur et un agent de code : messages et morceaux en direct, appels d'outils et demandes d'autorisation, diffs, plans,
commandes. Relevé du 28 novembre (sources de seconde main, à vérifier sur le dépôt) : Claude Code par l'adaptateur de
Zed, Codex CLI, Gemini CLI, Augment, Qwen Code et d'autres (25 à 50 agents selon les sources) ; un registre d'agents
depuis janvier 2026 ; un premier brouillon de la version 2 le 20 juillet 2026 ; licence Apache-2.0 annoncée ; une crate
Rust `agent-client-protocol` ([docs.rs](https://docs.rs/crate/agent-client-protocol/0.3.0/source/README.md)).

## Ce qui est demandé

1. **Côté client** : l'hôte parle ACP aux agents ; l'IDE et le site affichent ce flux avec nos vues (messages, outils,
   diffs, plans, demandes d'accord en cartes oui / non). Tout agent compatible se branche sans code neuf.
2. **Côté agent** : notre équipier s'expose aussi en ACP, utilisable dans Zed et les éditeurs compatibles.
3. **Les capacités déclarées** par agent (commandes `/`, mode plan, choix du modèle, veto avant écriture, reprise de
   session) : ce qu'un agent ne sait pas faire reste dans l'interface, désactivé, avec une phrase qui dit pourquoi.
4. **Un nœud agent générique** dans les graphes : il parle ACP, quel que soit l'agent derrière ; les tours qu'il produit
   entrent dans la mémoire, le journal et le récapitulatif du matin comme ceux de l'équipier.
5. **D'abord une étude** : l'état réel d'ACP (version, crate Rust, licence au dépôt), l'adaptateur de Claude Code, et ce
   que le flux donne vraiment (veto avant écriture, usage et coût par appel, compaction).

## Les règles d'Anthropic pour Claude Code dans notre produit

Relues le 29 novembre 2026 (elles corrigent la lecture du 28, qui concluait « clé d'API obligatoire » sans distinguer
les deux cas ci-dessous). Sources :
[Legal and compliance](https://code.claude.com/docs/en/legal-and-compliance) (la page qui tranche),
[SDK de Claude Agent](https://code.claude.com/docs/en/agent-sdk/overview),
[Authentication](https://code.claude.com/docs/en/authentication),
[l'article du support sur le SDK et les plans](https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan)
(mis à jour le 7 octobre 2026), les [Consumer Terms](https://www.anthropic.com/legal/consumer-terms).

**(A) Le produit embarque le SDK et propose la connexion par l'abonnement Claude : interdit sans accord préalable.**
Anthropic ne permet pas aux développeurs tiers de proposer la connexion claude.ai dans leurs applications, ni de faire
passer les requêtes par l'abonnement de leurs utilisateurs, ni de recueillir, garder ou relayer leurs identifiants.
Peu importe que la connexion passe par le parcours officiel : c'est l'offrir qui est interdit. La voie : une clé
d'API, ou un accord par leur équipe commerciale.

**(B) L'utilisateur installe et connecte lui-même Claude Code, et rag3weaver le pilote : permis, sous conditions.**
La page légale réserve expressément le cas d'un utilisateur connecté au binaire Claude Code non modifié avec son propre
abonnement, y compris quand une plateforme héberge Claude Code. Les conditions :
- accepter les Commercial Terms d'Anthropic si le produit installe ou fait tourner Claude Code ;
- ne pas modifier le binaire, ne désactiver aucune de ses méthodes de connexion ;
- ne jamais payer, revendre ou intermédier l'usage de Claude pour le compte des utilisateurs, ni toucher à leurs
  identifiants : chacun se connecte avec ses moyens et est facturé directement ;
- l'utilisateur se connecte dans Claude Code lui-même, jamais par une interface de rag3weaver ;
- la marque : « rag3weaver fait tourner Claude Code » est permis ; « Claude Code » dans le nom de notre produit ou
  d'une de ses fonctions, non (« Claude Agent » est permis), ni rien qui suggère un soutien d'Anthropic.

Un point technique : si `ANTHROPIC_API_KEY` est posée dans l'environnement, Claude Code la préfère à l'abonnement.
L'hôte lance Claude Code dans un environnement propre et dit quel compteur l'utilisateur consomme. Essai du
29 novembre : le SDK Agent 0.2.189, sans clé, s'est connecté par l'abonnement (`apiKeySource: none`) ; une question
d'une phrase a coûté environ 80 000 jetons d'entrée, presque tous dans les consignes et les outils de Claude Code :
des sessions longues qu'on reprend, pas une session par question.

**Les zones grises**, à lever par l'équipe commerciale d'Anthropic, seule voie listée, le moment venu :
- un adaptateur ACP qui passe par le SDK reste-t-il « le binaire non modifié, connecté par l'utilisateur » ?
- l'usage automatique : les limites affichées supposent un usage « ordinaire et individuel », jamais chiffré. Anthropic
  documente l'usage par script (`claude setup-token`, un jeton d'un an pour la CI et les scripts ; les sessions de
  fond). Des quêtes de nuit sur son propre compte entrent dans ce cadre ; un essaim continu sur un seul abonnement,
  peut-être pas ;
- les Consumer Terms (Free, Pro, Max, Ultra) disent « usage non commercial » ; le plan Team relève des Commercial Terms.
  C'est l'affaire de chaque utilisateur avec son contrat ; pour Lucie elle-même, un plan Team ou l'API le jour où des
  quêtes tournent pour des clients.

## Les trois formules commerciales (Lucie, 29 novembre 2026)

1. **rag3weaver chez le client** : il installe rag3weaver et son Claude Code sur ses machines, connecte son compte
   Claude ; rag3weaver le pilote par ACP. L'abonnement à rag3weaver paie notre produit (de l'ordre de 250 € par mois).
2. **rag3weaver hébergé par nous, une instance par client** : nous hébergeons rag3weaver, l'index, la ruche et les
   quêtes de nuit ; **le client connecte lui-même son propre compte Claude** (Team, Enterprise ou sa clé d'API) dans le
   Claude Code de son instance, et paie Anthropic directement. Notre prix (de l'ordre de 400 € par mois) paie
   l'hébergement, la machine, rag3weaver, la mise en place et le suivi, **jamais Claude**. Interdit : un compte Claude
   à nous, dédié à un client, dont nous revendrions l'usage.
3. **Sans Claude** : l'instance tourne avec Gemini, DeepSeek et les petites mains, sur la clé du client ou sur la
   nôtre ; bâtir un produit sur l'API d'un fournisseur et le facturer est l'usage normal de ses conditions
   commerciales (à relire pour chaque fournisseur avant de le faire).

Une ligne de la documentation du produit le dit à l'utilisateur : son usage de Claude Code relève de son contrat avec
Anthropic ; pour un usage professionnel, Anthropic propose les plans Team et Enterprise, ou l'API.

## Le nœud « un tour d'agent » (Lucie, 29 novembre 2026)

Un agent externe est opaque pendant qu'il réfléchit, mais tout ce qu'il fait passe par des prises où notre graphe
reprend la main. Il devient un nœud, `AgentTurnNode`, le même quel que soit l'agent ; toute l'orchestration et toutes
les règles restent en graphe, seule la boucle interne d'un tour est une boîte noire.

**Entrées**

- `agent` : l'adaptateur (`teammate`, `claude-code`, `codex`, `gemini-cli`…), déclaré dans une table avec ses capacités.
- `session` : la poignée d'une session persistante à reprendre, ou rien pour en ouvrir une. Gardée dans l'instance du
  gabarit : le tour suivant reprend la même session et ne repaie pas le coût d'ouverture (environ 80 000 jetons pour
  Claude Code, essai du 29 novembre).
- `prompt` : la demande de ce tour.
- `context` : les blocs à injecter ce tour-ci (rappel de la mémoire, ticket, éclaireur, rapport du tour précédent) ;
  en reprise, seulement ce qui est neuf, pour que le cache de l'agent tienne.
- `tools` : nos serveurs MCP et nos graphes-outils offerts à ce tour.
- `workspace` : l'espace de la tâche, celui que regarde le filet.
- `on_permission`, `on_write` : deux sous-graphes (la porte, la table de surveillance, une carte pour l'utilisatrice)
  qui répondent à ses demandes d'accord et jugent ses écritures.
- `limits` : le délai, le nombre de pas, le plafond de coût si l'agent rapporte l'usage.

**Sorties**

- `report` : sa réponse finale.
- `trace` : ses appels d'outils, plans et diffs, écrits par l'hôte (la première couche du rapport, vision du
  28 novembre).
- `diffs` : ce qui a changé dans l'espace, accepté ou refusé.
- `session` : la poignée à garder pour le tour suivant.
- `usage` : les jetons et le coût, ou vide avec la raison si l'agent ne les rapporte pas.
- `status` : fini, arrêté, échoué, en attente d'un accord.
- `events` : le flux en direct, qu'un nœud d'attente (`ListenNode`, mode `each`) suit une fin à la fois.

**Les quatre prises pendant le tour**

1. Nos outils sont des graphes : chaque appel de l'agent à un de nos outils MCP fait tourner un de nos graphes.
2. Ses demandes d'accord sont répondues par `on_permission`.
3. Ses fichiers et ses terminaux passent par nous quand l'agent les délègue au client (capacités `fs` et `terminal`
   d'ACP) : chaque écriture devient un événement de `on_write`. Sinon, le filet sur le disque juge après coup.
4. Son flux d'événements nourrit la trace, l'affichage et le compte du temps.

Avant le tour, le graphe compose `prompt` et `context` ; après, tout redevient graphe (tests, citations, revue,
merge, archiviste, récapitulatif) et c'est lui qui choisit le tour suivant : relancer avec un motif, passer à une
petite main, ou à un autre agent. Ce qu'un agent ne sait pas faire (reprendre une session, rapporter l'usage,
déléguer ses écritures) est dit par sa table de capacités ; le nœud rend la sortie vide avec la raison.

## Le fil de conversation (Lucie, 29 novembre 2026)

ACP donne à l'utilisatrice une vraie session connectée dans notre interface : la réponse en direct, chaque appel
d'outil en carte avec son état, le plan coché au fur et à mesure, les diffs quand ils se produisent, les demandes
d'accord en cartes oui / non, les commandes `/` et les modes que l'agent annonce ; écrire envoie un tour de la même
session, arrêter un tour est possible, et rouvrir une session la rejoue (`session/load`, quand l'agent le sait). C'est
l'hôte qui tient la connexion, pas l'écran : le même fil se suit à la fois dans l'IDE, le terminal et le site, et
continue la nuit.

**Écrire pendant un tour.** ACP ne prévoit pas de message glissé au milieu d'un tour. Deux étages :

1. **Le geste générique, côté hôte, pour tout agent** : un message écrit pendant un tour est, au choix de
   l'utilisatrice,
   - **« après ce tour »** (par défaut) : mis en file, affiché « en attente » dans le fil, envoyé de lui-même comme le
     tour suivant ;
   - **« maintenant »** : l'hôte arrête le tour (`session/cancel`) et renvoie aussitôt le message, précédé d'une ligne
     qui dit à l'agent où il en était.
2. **La capacité native, quand l'agent l'annonce** : par l'extensibilité d'ACP (une capacité annoncée, une méthode
   `_…` ou un champ `_meta`), un adaptateur qui sait recevoir un message en cours de tour (le SDK de Claude Agent le
   sait) le reçoit directement ; la table des capacités de l'agent le dit, et l'hôte n'utilise alors ni la file ni
   l'arrêt. Pour l'adaptateur de Claude Code : proposer la capacité en amont ; en attendant, un petit fork à nous,
   temporaire (l'adaptateur est un projet ouvert, licence à lire au dépôt ; les règles d'Anthropic interdisent de
   modifier le binaire de Claude Code, pas l'adaptateur), abandonné dès que l'amont l'accepte.

D'abord l'étage 1, qui marche partout dès le premier jour ; l'étage 2 ensuite, là où il existe.

## Le témoin

Par un vrai hôte, rouge d'abord : un faux agent ACP (un petit binaire de test) branché à l'hôte ; un message envoyé par
le chat de l'IDE arrive à l'agent, sa réponse en morceaux, un appel d'outil et sa demande d'accord reviennent dans le
fil ; un refus de l'accord bloque l'écriture ; le tour entre dans le journal de la tâche.
