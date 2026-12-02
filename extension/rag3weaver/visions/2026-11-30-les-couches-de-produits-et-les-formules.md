# Les couches de produits et les formules

30 novembre 2026. Lucie : « un backend plein texte seul en service, rag3db seul en service, rag3weaver en données seules,
rag3weaver en exécution de workflows, la ruche… plusieurs licences ? » Puis : « une formule sans inférence, comme
LiveKit : l'inférence intégrée se désactive, et s'ils apportent leurs propres modèles, ça fait 250 € par mois le service
sans inférence ». Les prix sont des ordres de grandeur, à ajuster aux premiers clients.

## Les couches

Chacune s'appuie sur la précédente et peut se vendre seule ; toutes ne deviennent pas des produits hébergés.

| Couche | Ce que c'est | Statut proposé |
|---|---|---|
| lucivy | le moteur plein texte | **open source**, publié ; la porte d'entrée des développeurs |
| rag3db | la base graphe et vecteurs | brique, sous LRSL ; pas de service hébergé seul (un métier d'exploitation, avec astreinte) |
| rag3weaver « données » | un backend indexé, interrogé par recherche et MCP, sans calcul | la porte d'entrée produit : « ton dépôt indexé, interrogeable depuis ton agent de code » |
| rag3weaver « workflows » | l'exécution de graphes déclarés | compris dans la ruche, pas vendu seul d'abord |
| la ruche | les essaims d'agents, l'IDE, la mémoire, les rendez-vous | le produit phare |

## Les licences

- **lucivy** est open source.
- **rag3db et rag3weaver** sont sous la LRSL (Luciform Research Source License), une licence **à source disponible** :
  code visible, modifiable et compilable par tous, usage libre pour la recherche, l'usage personnel et les structures
  sous le seuil de revenus de la licence ; au-delà, une licence commerciale. Le code d'origine de Kuzu garde sa licence
  MIT. Dire « source disponible », jamais « open source », pour ces deux-là.
- C'est le modèle « fair source » : les petits adoptent gratuitement, les grandes entreprises paient même quand elles
  hébergent elles-mêmes, l'hébergé est payant pour tous.

## Les formules

| Formule | Ce que le client a | Inférence | Prix |
|---|---|---|---|
| Gratuit | lucivy ; rag3weaver auto-hébergé sous le seuil LRSL | ses propres modèles | 0 |
| Essai | la ruche hébergée | la nôtre, bornée en dollars et en durée, **annoncée dès l'inscription** | 0 |
| Cloud sans inférence | la ruche hébergée par nous : index, workflows, mémoire, rendez-vous | **ses propres modèles**, par rôle (son compte Claude, ses clés, ses serveurs) ; l'inférence intégrée est désactivée | ~250 € par mois |
| Ruche gérée | la même instance, inférence comprise, un interlocuteur | la nôtre, sur API puis sur nos GPU, sous des plafonds contractuels | ~6 000 € par mois |
| Auto-hébergé commercial | rag3weaver chez le client, au-dessus du seuil LRSL | la sienne | sur devis |
| Entreprise (plus tard) | connexion unique, audit, hébergement dans son nuage, engagement de service | au choix | sur devis |
| Crédits (plus tard) | le client prépaie des crédits, chaque appel de modèle les consomme au coût plus une marge | la nôtre | à l'usage |

**Pourquoi cette grille :**

- **sans inférence, la marge est sûre** : nous ne payons que l'hébergement, aucun client gourmand ne la mange ;
- **la ruche gérée vend l'absence de souci** : pas de clé, pas de facture de modèle. La marge vient de l'inférence, qui
  passe des API à des GPU loués puis achetés quand la charge est régulière, sans changer le prix ;
- **on monte naturellement** d'une formule à l'autre : l'essai montre la valeur, le cloud sans inférence la garde, la
  ruche gérée retire le souci des modèles ;
- **un pilote de trois mois** à prix réduit, avec un objectif écrit (tant de tickets livrés), ouvre la ruche gérée aux
  équipes qui ne signeront pas le tarif plein d'emblée ;
- **la fin d'un essai** vient après un premier vrai résultat (un ticket fini et relu), avec ce que la ruche a fait,
  jamais au milieu d'un plan.

**Conditions d'usage des fournisseurs** : dans le cloud sans inférence, le client branche lui-même son compte de modèle,
l'usage que les conditions d'Anthropic permettent ; notre prix ne paie jamais Claude
(`docs/orchestration/tickets/2026-11-28-un-protocole-d-agent-et-ses-adaptateurs.md`). Revendre l'inférence d'un
fournisseur (ruche gérée, crédits) se vérifie dans ses conditions commerciales, fournisseur par fournisseur.

## Ce que le produit doit avoir

| Brique | Pour |
|---|---|
| ○ un réglage déclaré « inférence intégrée » par instance, les modèles du client branchés par rôle | cloud sans inférence |
| ○ le plafond de dépense par tâche, puis par client et par mois (le registre des dépenses existe) | essai, ruche gérée, crédits |
| ○ la fin d'essai : arrêt propre, bilan de ce qui a été fait | essai |
| ○ un compte de crédits par client, le paiement en ligne, l'arrêt propre au solde épuisé | crédits, plus tard |

## Une passerelle d'inférence, produit à part et couche de la ruche (Lucie, 1er décembre 2026)

« Un serveur d'inférence multi-modèles, des sécurités au choix, des clés d'API, des jetons de rafraîchissement, et le
contrôle exact des coûts » (après une offre de Kong reçue par LinkedIn). C'est **un autre produit de Luciform Research**,
et en même temps **une fonction de la ruche** quand on se sert du cadre pour de l'agentique. Le nom reste à trouver.

**Ce que fait Kong AI Gateway** (relevé du 1er décembre, d'après ses pages et des analyses tierces) :

- une passerelle devant les appels de modèles et les serveurs MCP, **sans cadre d'agents** ;
- l'attribution par **consommateur** et groupe de consommateurs (une équipe, une application, un client), avec des
  limites de jetons (entrée, sortie, total) calculées sur les comptes renvoyés par le fournisseur, et des plafonds en
  dollars d'après un prix par jeton déclaré ;
- la traçabilité jusqu'à la requête, l'export vers Grafana, Splunk ou Prometheus, la facturation par OpenMeter ;
- côté MCP : droits par outil et par groupe, limites de débit, authentification par utilisateur ;
- un noyau open source (relais, filtrage), les fonctions avancées payantes (limites de jetons, cache sémantique,
  nettoyage), l'entreprise sur devis. Concurrents : LiteLLM et Portkey (open source, MIT), Helicone, OpenRouter, la
  passerelle de Cloudflare.

**Notre différence** : Kong sait quel consommateur a dépensé ; nous savons **quel travail** a coûté quoi. Chaque appel
est signé de sa tâche, de son agent et de son pas, réservé au pire cas avant l'appel, et une tâche s'arrête proprement à
son plafond à la fin d'un pas.

**Ce qui existe** : plusieurs fournisseurs derrière une même interface (Vertex, Anthropic, compatibles OpenAI), les rôles
de modèles, les tables de prix, le registre des dépenses signé par tâche, le plafond d'essai, le juge des accords, les
résultats bornés.

| Brique manquante | Pour |
|---|---|
| ○ une route compatible OpenAI (et Anthropic), servie par l'hôte | brancher n'importe quel outil |
| ○ des clés par client, rattachées à des groupes, avec rotation et jeton de rafraîchissement | l'attribution par appelant, comme Kong |
| ○ des limites de jetons et des plafonds en monnaie par clé, groupe et tâche, sur les comptes du fournisseur | le contrôle exact |
| ○ le repli d'un fournisseur sur l'autre, et le cache de réponses | la disponibilité, le coût |
| ○ des garde-fous au choix (données personnelles masquées, sorties filtrées), déclarés | les sécurités |
| ○ l'export des usages (OpenMeter, Prometheus, nos tableaux) | la refacturation |

**Le nom : nect4r** (Lucie, 1er décembre), dans la famille de rag3db et rag3weaver, et l'image de la ruche (les jetons sont
le nectar qu'on récolte et qu'on compte). Les noms de produits sont anglais. À vérifier avant de l'adopter pour de bon :
les marques déposées (classes 9 et 42) et le nom de domaine, avec ceux de rag3weaver et de LuciformResearch.
L'accroche : **« A nectar for you to retrieve. »** (Lucie, le jeu sur le RAG), et en sous-titre **« Every token, accounted
for. »**. Une première maquette de la page d'accueil, privée : https://claude.ai/artifact/1k6R94whSLjEJFVcuXaKhu.

**« Une inférence du futur »** (Lucie, 1er décembre) : sans cadre d'agents, la passerelle offre de petites choses utiles,
**sans les imposer** ; chacune est éteinte par défaut et s'allume par client, par clé ou par requête :

- **la session, notion abstraite et jamais obligatoire** : l'appelant qui le veut passe une clé de session (un en-tête) ;
  si elle n'existe pas encore pour sa clé d'API, la session est créée à la volée, sinon l'appel s'y rattache. Elle porte
  son coût, sa durée et son fil. Sans clé de session, rien ne change ;
- **la traçabilité cherchable** : les requêtes et les réponses indexées dans rag3db, en plein texte (lucivy) et par le
  sens (« quand le modèle a-t-il proposé de supprimer cette table ? », « quelles réponses citent tel client ? »), par
  client, par clé et par session, sous une rétention déclarée, et jamais pour un client qui ne l'a pas allumée ;
- **chaque appel d'outil horodaté au moment même** : la passerelle voit passer l'appel émis par le modèle (dans sa
  réponse) et son résultat rendu par l'appelant (dans la requête suivante). Elle note pour chacun son **numéro dans le
  tour** (l'index de l'appel d'outil), son **numéro dans la session**, l'**instant exact où le modèle l'a émis** (le
  morceau du flux qui le porte) et l'**instant où le résultat est revenu**, donc la durée d'exécution côté appelant. Ces
  heures sont prises à l'instant de l'événement, **jamais à l'écriture en base**, qui vient après et peut être différée ;
- **la mémoire, en outils** : les outils de la mémoire longue (rappeler, écrire une fiche) offerts au modèle comme des
  outils de plus, ou un rappel injecté en contexte, au choix de l'appelant.

| Brique manquante | Pour |
|---|---|
| ○ les sessions de la passerelle (regroupement, coût, fil) | la session abstraite |
| ○ l'index des requêtes et réponses par client, avec sa rétention | la traçabilité cherchable |
| ○ les outils de la mémoire offerts à travers la passerelle | la mémoire sans cadre |

**Les outils MCP dans nect4r** (Lucie, 1er décembre). Kong se place devant des serveurs MCP existants : authentification,
limites de débit, journal, droits outil par outil et par groupe, connexion OAuth par utilisateur aux serveurs MCP.
nect4r fait de même, avec ses atouts : les mêmes clés et services pour les modèles et pour les outils, et les appels
d'outils MCP dans la même trace cherchable, horodatés à l'événement, avec leur coût. Il peut aussi servir comme outils
MCP des graphes **déjà déclarés**.

**La frontière entre les deux produits** : dans nect4r seul, **on n'édite pas les graphes**. On branche des serveurs MCP,
on choisit et on règle des outils livrés ou déclarés, rien de plus. Composer, personnaliser et éditer ses propres graphes
(l'éditeur, les gabarits, l'agent qui écrit ses graphes) reste la valeur de rag3weaver et de la ruche, ce qui fait de
nect4r une porte d'entrée naturelle vers eux.

| Brique manquante | Pour |
|---|---|
| ○ la passerelle devant des serveurs MCP : clés, droits par outil, limites, journal, OAuth par utilisateur | les outils sous contrôle |
| ○ les appels MCP dans la trace et le registre des dépenses | une seule vérité pour modèles et outils |
| ○ des graphes déclarés servis comme outils MCP, en lecture seule dans nect4r | des outils sans écrire de serveur |

**Les prix des modèles, à jour sans les deviner** (Lucie, 1er décembre). Kong déclare les prix à la main par cible de
modèle (entrée, sortie, lecture en cache, multiplicateurs au-delà d'un seuil de contexte), avec un catalogue et des
surcharges dans son produit de gestion des coûts ; personne ne lit les pages des fournisseurs à la volée. LiteLLM tient
un fichier public des prix et des contextes de centaines de modèles (`model_prices_and_context_window.json`, MIT).

- **une copie du seul fichier**, pas un sous-module (le dépôt entier serait tiré par chaque clone et chaque worktree),
  rangée dans les gabarits avec sa source, le commit de LiteLLM, la date et la notice MIT ;
- **notre table de prix déclarée reste la vérité** et surcharge ce catalogue, et la copie de l'utilisatrice surcharge
  les deux ;
- **la mise à jour en intégration continue**, chaque semaine : une tâche planifiée récupère le fichier à un commit
  précis, calcule les écarts avec la copie (« deepseek-v4.1-flash : sortie 1,10 → 0,90 USD par million »), et **ouvre
  une demande de fusion** avec ce résumé ; jamais de fusion automatique, un humain valide. Plus tard, la même chose comme
  rendez-vous déclaré de la ruche (un graphe planifié), pour que le produit se serve de lui-même ;
- **le rapprochement avec la facture du fournisseur** (l'export d'une journée de facturation), la seule source exacte :
  « le registre et la facture diffèrent de 0,3 %, voici pourquoi ».

| Brique manquante | Pour |
|---|---|
| ○ la copie du catalogue de LiteLLM et son lecteur, sous notre table | des prix de départ pour tous les modèles |
| ○ la tâche hebdomadaire qui ouvre une demande de fusion avec les écarts | des prix à jour, validés |
| ○ le rapprochement du registre avec une facture exportée | l'exactitude prouvée |

## L'ordre pour faire entrer de l'argent (Lucie, 1er décembre 2026)

nect4r (avec les clés du client) et t0w3r (graine du 1er décembre, rag3weaver qui gère l'infrastructure déclarée) se
monétisent **sans GPU à nous** : le client paie ses modèles à ses fournisseurs, nous vendons le logiciel, à un coût par
client faible (hébergement, base, index de la trace). Le vrai coût est le temps de vente et de support : des formules en
**libre-service**, achetées sans rendez-vous.

1. **nect4r en libre-service, avec les clés du client** : une formule gratuite limitée, une formule équipe à petit prix
   mensuel, l'entreprise sur devis. La plupart des briques existent dans l'hôte ; il se vend sur ce que les autres n'ont
   pas (le coût par tâche d'agent, la trace cherchable, les sessions, la mémoire). La première rentrée régulière.
2. **La ruche**, à ~250 € par mois sans inférence, puis la ruche gérée.
3. **t0w3r**, sur la base de la ruche et de nect4r, quand le retour en arrière et les garde-fous sont éprouvés :
   toucher à l'infrastructure d'un client demande une confiance élevée.

Des produits rentables dès les premiers clients, sans investissement matériel, qui financent le produit phare.

## Notre « redis » à nous, un hôte rag3weaver spécialisé (Lucie, 1er décembre 2026)

Pour t0w3r, un état partagé qui suit l'infrastructure partout, **implémenté dans rag3weaver** et non emprunté : t0w3r
ouvre simplement un hôte rag3weaver spécialisé, dont le backend est un magasin de clés et de valeurs.

- **Le magasin** : des clés et des valeurs (texte, JSON, compteurs, listes), une expiration par clé, sur rag3db, donc
  durable ; un étage en mémoire pour les clés chaudes, déclaré par préfixe.
- **La publication et l'abonnement** par le bus d'événements de l'hôte : un changement de clé est un événement, et **une
  réaction déclarée (un graphe) peut s'y brancher** (« quand `deploy/shop-api/state` passe à `failed`, préviens et
  propose un retour en arrière »). C'est ce qu'aucun redis n'offre.
- **L'accès** : une API HTTP et un outil MCP pour les agents, sous les mêmes clés et les mêmes services que nect4r
  (droits par préfixe : lecture seule sur `config/*`, écriture sur `jobs/*` ; réseaux autorisés ; audit). Le protocole
  Redis (RESP) en compatibilité partielle plus tard, si des applications le demandent.
- **L'historique cherchable** : chaque écriture d'un agent tracée et réversible, comme le reste de t0w3r.
- **La réplication déclarée** entre environnements (la configuration de la production copiée en préproduction, jamais
  l'inverse).
- **La limite honnête** : ce n'est pas un cache à la microseconde comme redis en mémoire ; c'est un état partagé, durable
  et observable. La latence se mesure avant de promettre un usage de cache.

**Le flux et l'événementiel distribué** (Lucie, même jour) : au-delà des requêtes, s'abonner et recevoir en continu,
toujours chiffré et sous les mêmes clés :

- **SSE** (flux d'événements sur HTTP) pour s'abonner simplement, à travers les proxys ; **WebSocket** quand il faut
  écrire et recevoir sur la même connexion ; **gRPC** en flux pour les services, plus tard ;
- **un journal d'événements durable** sur rag3db, par sujet : chaque abonné relit depuis sa dernière position après une
  coupure (au moins une fois, avec accusé de réception), et des groupes de consommateurs se partagent un sujet, à la
  manière de NATS JetStream ou de Kafka, sans emprunter leur serveur ;
- **entre hôtes**, des connexions mutuellement authentifiées (TLS mutuel) et des événements signés, pour qu'un hôte de
  t0w3r sur une machine du client relaie vers un autre sans qu'un tiers puisse injecter ;
- les mêmes droits par sujet que par préfixe de clé, et le même audit.

**Chacun n'allume que ce qu'il veut, et déclare qui parle à qui** (Lucie, même jour) :

- **les protocoles s'activent un par un**, par hôte ou par service (SSE seul, ou SSE et WebSocket, gRPC plus tard) ; un
  protocole éteint n'écoute pas du tout ;
- **une table déclarée dit qui peut se connecter à qui, et comment**, à la manière des « intentions » d'un service mesh :
  « `worker` peut s'abonner aux sujets `jobs/*` de `api` par SSE, sans écrire » ; « `billing` peut écrire `invoices/*`
  par HTTP, jamais par WebSocket » ; « rien n'entre en production depuis `preview` ». Ce qui n'est pas permis est refusé
  avant d'atteindre le service, dit en clair et noté dans l'audit ;
- **une bibliothèque cliente, avec des aides pour tout** (se connecter, s'abonner et reprendre depuis sa position,
  écrire, lire une clé, recevoir un webhook signé, gérer la rotation des clés) : on n'utilise que ce que la table
  permet, et une aide refuse tôt, avec la règle qui manque, ce que l'hôte refuserait.

| Brique manquante | Pour |
|---|---|
| ○ le gabarit de backend « état » (clés, valeurs, expiration, étage en mémoire) | le magasin |
| ○ les événements de changement de clé, et des réactions qui s'y branchent | la publication et l'abonnement |
| ○ l'API HTTP et l'outil MCP sous l'IAM de nect4r | l'accès sécurisé |
| ○ le journal d'événements par sujet, la reprise depuis une position, les groupes de consommateurs | l'événementiel distribué |
| ○ SSE et WebSocket sous les mêmes clés ; TLS mutuel et événements signés entre hôtes | le flux sécurisé |
| ○ les protocoles activés un par un, et la table déclarée de qui parle à qui | le contrôle des connexions |
| ○ la bibliothèque cliente et ses aides (Rust, TypeScript, Python) | l'usage simple |

**Le scénario qui le montre** (Lucie, 1er décembre) : « j'ai cinq services déployés ; je voudrais que `shop-api` envoie
des jobs que seul `worker` lise, par ce protocole ». L'agent le fait en **un appel d'outil et une carte d'accord** :

1. il lit les services déployés et la table des connexions ;
2. il propose, joué à vide : le sujet `jobs/orders`, la règle « `shop-api` écrit, `worker` s'abonne par SSE, personne
   d'autre », les clés à émettre, et les quelques lignes de la bibliothèque cliente à ajouter de chaque côté ;
3. une carte d'accord le montre en clair ; un « oui » l'applique, et la trace le garde, réversible ;
4. au besoin, **une clé publique** : une clé publiable, sans secret, limitée à s'abonner à des sujets déclarés publics
   (le tableau de bord d'un client dans son navigateur), et, pour les services entre eux, une paire de clés par service
   (signature des événements, la clé privée restant dans le coffre du service).

Messagerie, événements, flux ou état partagé : la même table, les mêmes clés, le même audit, configurés en parlant.

**Les secrets, à la manière d'Infisical** (Lucie, 1er décembre) : t0w3r garde aussi les secrets de l'infrastructure,
dans le même hôte spécialisé, mais à part de l'état partagé :

- **chiffrés et versionnés** : chiffrement par enveloppe (une clé par projet et par environnement, elle-même chiffrée par
  une clé maîtresse que le client peut garder chez lui), chaque modification est une version, et l'on revient à une
  version précédente comme pour un déploiement ;
- **par environnement** (production, préproduction, aperçus), avec l'héritage déclaré (la préproduction reprend la
  production sauf ce qu'elle surcharge, jamais l'inverse) ;
- **injectés au déploiement** dans les services, comme variables ou fichiers, sans passer par le code ni par l'image ;
- **les agents ne voient jamais la valeur** : ils manipulent des références (`secret://shop-api/production/DB_URL`),
  proposent d'en créer, d'en tourner ou d'en retirer, toujours par une carte d'accord ; la valeur est saisie par la
  personne, dans un champ à part, jamais dans la conversation ;
- **tout passe par des poignées, et tout retour est relu** (Lucie, même jour) : un agent peut tout faire avec un secret
  (le passer à une commande, l'injecter, le tourner), mais seulement par sa poignée. Quand une poignée sert, l'hôte, qui
  connaît la valeur, **relit le texte rendu à l'agent avant de le lui donner** et masque toute fuite : la valeur entière,
  ses formes encodées (base64, URL), **tout passage qui reproduit au moins `k` caractères consécutifs du secret, où
  qu'ils soient dans le secret** (début, milieu ou fin ; `k = min(12, moitié de la longueur du secret)`, un secret très
  court n'étant masqué qu'en entier ; l'hôte découpe chaque secret en fenêtres de `k` caractères et les cherche toutes
  d'un coup dans la sortie), ainsi que les motifs connus de clés d'API. Les 4 derniers caractères seuls passent, la forme
  habituelle d'une clé masquée (« ••••7f3a »). L'idée de départ de Lucie (les 5 premiers caractères prolongés sur au
  moins `max(longueur de la fin + 4, 16)`) est un cas de cette règle, qui attrape aussi un fragment du milieu, de la fin,
  ou une valeur tronquée. Une fuite
  masquée est dite à l'agent (« un secret a été masqué dans cette sortie ») et notée dans l'audit. Les seuils sont dans une
  table déclarée ;
- **la rotation** déclarée par secret (tous les 90 jours, avec chevauchement), et **l'audit** de chaque lecture par un
  service, de chaque changement par une personne ;
- **les mêmes droits** que le reste (qui lit quel secret, depuis quel service et quel réseau) ;
- un pont possible vers un coffre que le client a déjà, par son API, plutôt que de lui imposer le nôtre.

| Brique manquante | Pour |
|---|---|
| ○ le coffre : chiffrement par enveloppe, versions, environnements et héritage | les secrets gardés |
| ○ l'injection au déploiement, et les références pour les agents | les secrets utilisés sans être vus |
| ○ la rotation déclarée et l'audit des lectures | les secrets tenus dans le temps |

## nect4r facture, et fait facturer (Lucie, 1er décembre 2026)

**Stripe pour l'encaissement, notre registre pour la vérité.** nect4r tient déjà ce qu'il faut pour facturer : chaque
appel, sa réservation avant, son coût réel après, par tâche, session, clé et client, les plafonds, l'historique.

- **le registre reste la source de vérité** ; Stripe n'est que la couche d'encaissement et de factures, nourrie par une
  synchronisation **agrégée et idempotente** (un total par client et par période, jamais un événement par jeton) ;
- **le rapprochement dans les deux sens** : ce que nous avons compté, ce que Stripe a facturé, ce que le fournisseur nous
  a facturé. D'où **la marge réelle d'une tâche d'agent**, et pas seulement le chiffre d'un abonnement ;
- nect4r devient la comptabilité de l'inférence de tout l'écosystème : la ruche, t0w3r et leurs clients.

**La facturation en service, par Stripe Connect** : nos clients bâtissent leurs propres produits d'IA, fixent leurs
prix, et nect4r gère pour eux les quotas, la consommation, les factures de leurs utilisateurs et l'encaissement. Une
**commission sur leur chiffre d'affaires** (de l'ordre de 4 %, le « 4 » du nom) est prélevée par Stripe Connect, qui
porte la partie réglementaire de l'encaissement. Même un client qui apporte ses propres clés rapporte alors davantage
que son abonnement.

| Chiffre d'affaires mensuel d'un client | Commission à 4 % (hors frais Stripe) |
|---|---|
| 25 000 € | 1 000 € |
| 100 000 € | 4 000 € |
| 1 000 000 € | 40 000 € |

**Tout ce qu'il faut pour vendre, aux clients de nos clients** (Lucie, même jour) :

- **un catalogue déclaré** : des produits, des plans et des abonnements (mensuels, annuels, avec un quota inclus et un
  prix au-delà), des **crédits prépayés** (achetés d'avance, consommés au coût plus la marge du client, avec un seuil
  d'alerte et un rechargement automatique au choix), et des offres combinées ;
- **les factures générées chaque mois**, numérotées, avec les mentions légales du vendeur (le client de nect4r), **payables
  par carte ou par virement** : pour un virement, la facture porte les coordonnées bancaires du vendeur et une référence
  unique, et le rapprochement du paiement reçu se fait par cette référence ; les relances et les avoirs suivent la même
  table ;
- **la TVA** selon le pays et le statut de l'acheteur, à vérifier avec un comptable avant de l'automatiser.

nect4r se place ainsi au sommet de la chaîne : il compte ce que chaque tâche coûte, fixe ce qu'elle se vend, encaisse,
facture, et prélève sa part au passage.

**Le marché** : OpenMeter (Apache), Orb, Metronome font la facturation à l'usage ; Lago est sous AGPL, donc écarté.
Notre différence : la tâche d'agent comme unité, la trace, et le tout dans la même passerelle. **La prudence** : 4 % se
compare à ce que coûtent ces outils et à ce que Stripe prend déjà ; un gros client négociera.

| Brique manquante | Pour |
|---|---|
| ○ la synchronisation agrégée et idempotente du registre vers Stripe | l'encaissement |
| ○ le rapprochement registre, Stripe, fournisseur | la marge réelle par tâche |
| ○ les tarifs des clients, leurs utilisateurs et Stripe Connect avec la commission | la facturation en service |
| ○ le catalogue : produits, plans, abonnements, crédits prépayés et leur rechargement | vendre |
| ○ les factures mensuelles, le paiement par virement et son rapprochement par référence, relances et avoirs | facturer |

## Les logos (Lucie, 1er décembre 2026)

Retenus à l'essai, faits avec un générateur d'images, à revoir si l'usage les trouve laids :

- **nect4r** : `logos/nect4r.png`, une alvéole ouverte en arche, une goutte de nectar cochée (« chaque goutte est
  comptée »), le « 4 » ambré ;
- **t0w3r** : `logos/t0w3r.png`, une tour de mage sombre coiffée d'un chapeau, bâtie en blocs comme des conteneurs, des
  fenêtres en invite de terminal, une spirale (le retour en arrière), un sceau sur la porte (les accords). Lettres
  claires : à poser sur fond sombre.

Les maquettes, privées : nect4r https://claude.ai/artifact/1k6R94whSLjEJFVcuXaKhu, t0w3r
https://claude.ai/artifact/BqRmGojuV5igGmu8EFev7F.

À faire avant un usage public : une version vectorielle (SVG) de chacun, une icône simplifiée lisible à 32 px, et un
détourage propre de t0w3r (des éclats restent autour des lettres).
