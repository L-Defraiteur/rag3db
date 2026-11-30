# Le travail en flux, les rendez-vous déclarés

30 novembre 2026. Lucie : « on a dit « de nuit », mais abstrayons ce concept : une deadline ? toujours en flux ? le matin,
le soir, le vendredi, le lundi… imaginons une vraie équipe de dev qui travaillerait aussi la nuit ». « La nuit » et « le
récap du matin » sont notre cas à nous, pas un concept du produit.

## Trois choses distinctes

1. **Le travail est toujours en flux.** Une équipe d'agents n'a ni nuit ni matin : les tickets avancent sur le board au
   fil de l'eau. Les sessions ne dépendent pas de la personne qui leur parle et ne se passent pas la main entre deux
   équipes : il n'y a pas de « relève » entre agents.
2. **Ce qui a un rythme, ce sont les rendez-vous avec les humains**, déclarés par projet :
   - **les cadences** : un point chaque matin, un bilan le vendredi, une démo en fin d'étape, des notes de version ;
   - **les échéances** : « la page des véhicules pour le 15 », avec des points d'étape et une alerte dès qu'elle est
     menacée, pas le jour même ;
   - **l'urgence** : un vrai blocage prévient tout de suite la bonne personne, sans attendre un rendez-vous (la
     notification de l'équipier, déjà là).
3. **« Depuis ta dernière visite »** : le récapitulatif est relatif à la personne qui lit, pas à l'heure. Qu'elle revienne
   après une nuit, un week-end ou deux heures, elle reçoit ce qui s'est passé depuis qu'elle a regardé, à la bonne
   taille. C'est la forme générale du « récap du matin ».

## Dans le produit

- Le board en flux continu, comme aujourd'hui.
- **Un rendez-vous est un graphe déclaré** : un nœud déclencheur (une horloge, un événement comme « un jalon atteint » ou
  « dix tickets fermés », une échéance), un graphe qui rédige (récapitulatif, démo avec captures, notes de version),
  puis un canal (l'IDE, un mail, un salon de discussion), pour un public (l'utilisatrice, l'équipe, un client). Une
  équipe le règle à son rythme, sans recompiler.
- **« Depuis ta dernière visite »** s'ouvre avec l'IDE : la planche « Le matin » de la maquette, renommée.
- **Les échéances** ont leurs points d'étape et leur alerte de risque.

## Les briques

| Brique | Rôle |
|---|---|
| ○ `ScheduleTriggerNode` | une horloge déclarée (chaque soir à 18 h, le vendredi), qui lance un graphe |
| ○ `EventTriggerNode` | un événement de la ruche (jalon, nombre de tickets fermés, échéance proche) |
| ○ `DigestSinceNode` | ce qui s'est passé depuis un instant (la dernière visite d'une personne, le rendez-vous d'avant) : tickets, lots, notices, captures |
| ○ `DeliverNode` | un canal déclaré : l'IDE, un mail, un salon |
| ○ table `rendezvous.json` | les rendez-vous d'un projet : déclencheur, public, forme, canal |
| ✓ la notification de l'équipier | l'urgence |

## La replanification du lundi : la priorité machine (Lucie, 30 novembre 2026)

Deux priorités, deux rôles :

- **la priorité humaine** : urgent, haute, normale, basse, et les échéances. C'est l'intention, posée par l'utilisatrice ou
  l'équipe ;
- **la priorité machine** : un rang (1, 2, 3…) sur tous les tickets ouverts du board, l'ordre d'exécution que
  l'orchestrateur suit quand une équipe se libère.

La replanification est un rendez-vous livré par défaut (le lundi), et un graphe :

1. **le point sur l'en-cours** : les tickets en cours, ce qui avance, ce qui bloque depuis trop longtemps ;
2. **ouvrir depuis le backlog** jusqu'à la capacité déclarée de chaque équipe (une limite de tickets ouverts à la fois),
   les plus prioritaires d'abord ;
3. **le pré-calcul algorithmique**, déterministe et explicable :
   - les dépendances d'abord : un ticket ne passe jamais devant ce qui le bloque ;
   - les échéances, par la marge (la date moins l'effort estimé) ;
   - la priorité humaine, l'âge du ticket, l'affinité avec l'équipe.

   Les poids sont dans une table déclarée, et chaque rang porte sa raison (« bloque #47 ; échéance dans 4 jours ») ;
4. **l'agent ajuste** ce que l'algorithme ne voit pas :
   - des tickets qui touchent les mêmes fichiers, à grouper ;
   - un ticket en fait bloqué ou déjà à moitié fait ;
   - une estimation fausse.

   Il ne déplace qu'un nombre déclaré de tickets, et justifie chacun ;
5. **la vérification déterministe** :
   - les dépendances sont respectées ;
   - un urgent ne passe jamais derrière un normal sans justification, et il est alors signalé ;
   - les limites de capacité tiennent ;
   - la différence avec le plan d'avant est notée ;
6. **l'humain a le dernier mot** : une carte glissée sur le board est épinglée, et la machine ne la défait pas au plan
   suivant.

Pourquoi cet ordre : l'algorithme rend le plan reproductible et bon marché, l'agent apporte le jugement sur le contenu,
et la vérification empêche qu'un agent trompé (par le texte d'un ticket, par exemple) chamboule les priorités.

En semaine, un ticket urgent neuf ou un blocage levé relance seulement les étapes 3 et 5, sans agent, pour garder le rang
à jour.

| Brique | Rôle |
|---|---|
| ○ table `planning.json` | capacités par équipe, poids du score, nombre de déplacements permis à l'agent |
| ○ `RankTicketsNode` | le pré-calcul : rang et raison, dépendances d'abord |
| ○ `CheckPlanNode` | la vérification des invariants, la différence avec le plan d'avant |
| ○ épingles | les choix de l'utilisatrice sur le board, que le plan respecte |

## Contacter par « @ » (Lucie, 30 novembre 2026)

Dans un fil, la place de l'arobase dit l'intention :

- **« @ » en début de message, c'est contacter** : « @machin, il nous manque toujours la maquette pour avancer ; en
  attendant, on fait comme si… ». Le message part à machin, agent ou personne ;
- **« @ » ailleurs dans la phrase, c'est parler de quelqu'un** : une simple référence (qui est machin, son rôle, son
  canal), sans rien envoyer.

**Le contact, de bout en bout :**

1. **le destinataire reçoit le message** : une personne par son canal (la boîte « Pour toi » de l'IDE, un mail, un
   salon), avec le lien vers le fil ; un agent dans sa boîte, sous une forme faite pour un agent ;
2. **il répond dans le même éditeur** (Tiptap), pièces jointes comprises ;
3. **l'auteur du contact est notifié de la réponse, et l'agent du fil aussi.** Quand Lucie contacte quelqu'un depuis le
   fil d'un agent, la réponse va aussi à cet agent, marquée « initié par Lucie » : il sait que la question venait d'une
   personne et non de lui. **La notification de la réponse porte deux liens, chacun ancré à son endroit** : le fil de la
   conversation avec la personne ou l'agent contacté, et le fil de l'agent depuis lequel le contact est parti, au tour
   où il a été écrit. S'il est un agent, il n'attend pas : il continue ce qui ne dépend
   pas de la réponse, en fond ;
4. **à la réponse, il retrouve son contexte d'alors** : le contact porte une ancre sur le tour de la conversation où il
   a été écrit, que l'agent peut relire s'il en a besoin ;
5. **on voit toujours l'auteur du contact** : Lucie quand elle écrit dans le fil d'un agent, l'agent quand c'est lui
   qui contacte (« contacte truc pour avoir plus de précision »).

**Les garde-fous**, comme partout :

- une réponse, même d'un humain, n'accorde rien : un accord passe par une carte ;
- un agent ne contacte qu'un nombre borné de destinataires par tâche (table déclarée) ;
- une réponse qui ne vient pas n'arrête rien : l'agent a ses valeurs par défaut ou repose la question à un rendez-vous.

**Les briques** : la boîte des agents et les questions (`AskNode`, `ListenNode`) existent ; restent la résolution d'une
mention en destinataire (agent, équipe, membre avec son canal), la livraison par canal, et l'ancre de contexte.

## Des fils à sujets, et le ticket comme sujet (Lucie, 30 novembre 2026)

**Tout est un fil avec un sujet.** Une conversation entre deux personnes, ou le salon d'une équipe, est une liste de
sujets : un message court (le titre), et sa discussion dans un sous-fil, le format « epic » des équipes. **Un ticket est
un sujet avec un en-tête structuré** (état, priorités, rang machine, dépôts, lots) ; son fil est son sous-fil, qui peut
avoir ses propres sujets (« le schéma », « les images »).

**Le préfixe dit l'intention :**

- **« @machin » en début de message** : contacter (section précédente) ;
- **« #52 » en début de message** : le message part dans le fil du ticket #52, même écrit ailleurs (dans une conversation
  avec une personne, dans le fil d'un agent), et l'endroit où il a été écrit garde un renvoi (« → posté dans #52 ») :
  la discussion ne sort pas du ticket ;
- **« @ » ou « # » ailleurs dans la phrase** : une référence, avec son lien.

**`#courant`** (alias `#current`, `#active`, déclarés dans une table) : le ticket en cours de l'agent du fil, **résolu par
l'hôte au moment de l'écriture**, jamais deviné par l'agent après coup :

- un seul ticket actif : la puce devient aussitôt « #52 Ingérer le catalogue xlsx », visible avant l'envoi ;
- plusieurs : l'éditeur propose ses tickets actifs, le plus récent d'abord ; envoyé sans choix, le message reste dans la
  conversation avec une puce « à quel ticket ? » ;
- aucun : la puce le dit, et le message reste dans la conversation ;
- **« Nouveau ticket »**, toujours proposé dans ce choix : le message devient le brouillon d'un ticket neuf, et l'on se
  retrouve dans sa création (titre proposé d'après la première ligne, projet repris du contexte, contenu dans l'éditeur,
  pièces jointes comprises) ; créé, le ticket reçoit le message comme premier contenu, et la conversation garde le lien ;
- un agent peut écrire `#courant` aussi ; s'il a plusieurs tickets actifs, il doit en nommer un.

**Les passerelles, sans jamais copier :**

- « Faire un ticket de ce sujet » : le sous-fil devient le fil du ticket, tel quel, avec le lien des deux côtés ;
- un ticket apparaît aussi comme sujet dans le salon de son projet, et y répondre écrit dans son fil ;
- une conversation qui revient souvent sur un même ticket se voit proposer de s'y déplacer, jamais d'office.

**Les agents** écrivent dans le fil du ticket qu'ils traitent, comme un membre de l'équipe ; un contact par « @ » dans un
sous-fil garde son ancre sur ce sous-fil.

## Un salon natif, ouvert par Matrix (Lucie, 30 novembre 2026)

« Un équivalent de Slack ou de Discord, intégré ? »

1. **Le cœur reste à nous** : les fils à sujets ci-dessus (un salon par projet, des conversations privées, les tickets
   comme sujets, le contact par « @ », `#courant`, les ancres), dans l'hôte et dans rag3db. C'est ce qui rend
   conversations et tickets indissociables, ce qu'aucun Slack n'offre.
2. **L'ouverture par Matrix**, ensuite : un pont, par `matrix-rust-sdk` (Apache-2.0), qui expose salons et fils en Matrix.
   Une équipe suit alors la ruche depuis un client Matrix sur son téléphone, ou relie un salon à son Slack ou à son
   Discord par les passerelles Matrix existantes. Pour un client qui veut tout chez lui, un serveur Matrix en Rust
   (Tuwunel, issu de conduwuit, sous Apache-2.0 à vérifier à la version) peut tourner à côté de l'hôte.
3. **Zulip** (Apache-2.0) sert de modèle : ses sujets dans les salons sont nos fils à sujets, éprouvés par beaucoup
   d'équipes.

Écartés par la règle des licences (Apache, MIT ou BSD) : Revolt, Mattermost, Element (AGPL en tout ou partie).
