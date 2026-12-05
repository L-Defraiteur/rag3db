# Un agent n'appartient à personne, un ticket si : note d'étude

Lucie, 5 décembre 2026, par l'orchestration. C'est une étude : aucun code n'est engagé ici. Dans cette note, un
**ticket** est une tâche de l'hôte (un run `<tâche>:<parent>`). Un **agent** est une identité stable, sa clé
`agent:<nom>-<id>` (« Maurice »). Une **instance** est un agent au travail sur un ticket. Deux instances du même agent
sur deux tickets en même temps sont des **homonymes**.

## Ce que Lucie demande

1. **Ressusciter un agent à la complétion d'un ticket** : reparler à Maurice tel qu'il était en finissant le ticket
   13, il y a dix jours, avec son fil, sa L1 et ses fiches de ce moment-là. Il a pu travailler sur mille autres sujets
   depuis. Cette reprise ne touche pas son état courant.
2. **La mémoire immédiate par défaut.** Sans filtre, un agent obtient d'abord le ticket en cours (ses tours, ses
   sujets), puis l'historique de ce qu'il a accompli avant (ses tickets terminés, leurs conclusions, ses sujets),
   résumé ou en poignées, jamais en entier. Le reste s'atteint en élargissant.
3. **Des raccourcis de requête** sur sa L1 et ses tours, ceux de ses homonymes compris : « sur quelle plage horaire
   étais-je sur quels tickets », « la mémoire de tours de tel ticket ».
4. **Les poignées de ticket.** Quand un agent en interroge un autre, il reçoit une poignée vers la mémoire du ticket de
   son interlocuteur, à consulter au besoin. Est-ce à généraliser à toute conversation entre agents ? Les homonymes
   reçoivent-ils d'office les poignées des tickets des autres instances ?
5. **Privé ou public.** Un collègue peut vouloir que la mémoire de chat de son travail reste privée, ou qu'elle soit
   publique.

**Priorité (Lucie, 5 décembre)** : d'abord la mémoire liée au ticket (la portée par défaut : le ticket en cours, puis
le déjà-accompli de l'agent) et les raccourcis par agent nommé (Maurice, ses tickets, ses homonymes, la résurrection à
la complétion). Le privé et le public viennent après, et ne sont pas prioritaires.

## Ce qui existe déjà

| Brique | Où | Ce qu'elle donne |
|---|---|---|
| Clé d'agent stable | `Tache.agent_key`, déclarée ou frappée par l'hôte, sur disque ; `forked_from` sur la tâche | l'identité de Maurice, d'un ticket à l'autre |
| Tours signés | le rangement d'une conversation de tâche appelle `put_turn` sous `as_agent(clé)` ; `Turn.author`, `run`, `at`, `line_id` | qui a dit quoi, sur quel ticket, à quelle heure |
| Recherche par auteur | `search_turns {author: me}`, `recall_fiches` et `recall_apports` `{author, swarm}` | « mes tours », « mes fiches » |
| Rappel automatique | `recall_for_request` : tours résumés du fil, tours de l'agent dans ses autres conversations (`own_turns`), apports L1, fiches | une mémoire priorisée pour la demande |
| Fiches versionnées | `revision`, `put` avec `expected_revision`, `supersede_link` | l'histoire d'une fiche, pas encore une lecture « telle qu'au jour J » |
| Générations nommées | couches et rangs (`_couche`, `_depuis`, `_jusqu_a`), `commit_tagged` pour le plein texte, couches d'historique : **posées pour les bases de code seulement** | lire une base « au rang n », pas encore sur une base mémoire |
| Échange entre tâches | `list_project_peers`, `send_project_message`, `task_exchanges.json` (archi) | la porte par laquelle passerait une poignée de ticket |
| Poignées | le contrat `secret://<source>/<chemin>[@<version>]` et `HandleSource` (M1 et M2 des champs Secret) | la forme d'une référence courte, résolue par l'hôte, épinglée à une version |

## Ce qui manque

- **Lire la mémoire telle qu'elle était à une date ou à un événement.** Les générations de la base de code n'existent
  pas sur la base mémoire.
- **Un événement « ticket complété »** qui épingle cet état et lui donne un nom.
- **Une poignée de ticket** : une référence courte à la mémoire d'un ticket, résolue par l'hôte avec les droits du
  ticket.
- **La portée « ticket en cours »** comme défaut de toutes les lectures de mémoire d'un agent. Aujourd'hui, le défaut
  est toute la mémoire.
- **Le privé et le public** sur les tours et les fiches d'un ticket. Aujourd'hui, une mémoire déclarée est lisible par
  tout agent qui l'importe.

## La forme proposée

### 1. La mémoire immédiate, dans l'ordre et à son coût

Ce qu'une instance reçoit sans rien demander, dans cet ordre :

| Rang | Quoi | Sous quelle forme | Coût en contexte |
|---|---|---|---|
| 1 | le ticket en cours : ses tours | le fil lui-même (fenêtres actives et jachère, côté archi) | déjà payé par la conversation |
| 2 | les sujets du ticket, **tels qu'au début du ticket** (les fiches liées au ticket à son ouverture) | une liste de noms, avec leur ligne `about` | ~20 tokens par fiche, borné à 10 |
| 3 | l'historique de l'agent avant ce ticket : ses tickets terminés | une ligne par ticket (nom, date, conclusion en une phrase, poignée) | ~40 tokens par ticket, borné aux 5 derniers |
| 4 | tout le reste (tickets anciens, homonymes, mémoire générale) | rien d'injecté : atteint par une recherche qui élargit | 0 tant que ce n'est pas demandé |

La conclusion d'un ticket terminé est écrite à sa complétion, dans sa marque : une phrase et ses livrables. On ne la
recalcule pas à chaque lecture. Au total, le rang 2 plus le rang 3 tiennent sous ~400 tokens.

**Leur place, pour le cache** (accord avec archi) : après l'invite système et les outils, avant la conversation. Ils
**ne changent qu'à une frontière de ticket**, jamais d'un tour à l'autre : le préfixe envoyé au fournisseur reste
identique pendant tout le ticket, et son cache tient. Les fiches écrites ou touchées **pendant** le ticket n'entrent
donc pas dans le rang 2. Elles reviennent par le rappel automatique, en fin de contexte, qui ne touche pas le préfixe.

Les raccourcis suivent le même ordre. `recall_for_request`, `search_turns` et `recall_fiches` gagnent une portée
`scope: ticket` (le défaut), `agent` (tous les tickets de l'agent, les homonymes compris) et `all`. Les tours et les
fiches signés hors du ticket en cours sont atteints en élargissant, jamais servis d'office.

### 2. Les raccourcis par agent nommé : des références d'objet et leur menu

Les poignées de ticket et d'agent suivent **le contrat déjà conçu pour les objets du produit** (les menus contextuels,
ticket `docs/orchestration/tickets/2026-12-04-montrer-au-modele-la-progression-publiee-de-l-index.md`, sections
« showMenu » et « Durée des références et cache des menus »), au lieu d'en inventer un second :
- **une référence opaque à portée naturelle** : Maurice et le ticket 13 ont chacun une référence de projet stable (les
  alias `@maurice`, `#13`). Elle est la même quel que soit l'écran, la tâche ou le client qui l'affiche, elle ne se
  renouvelle pas quand le menu change, et une suppression ne recycle pas l'identité ;
- **`showMenu(ref)`**, une lecture sans effet de bord, rend les actions de l'objet dans l'état courant et sous les
  droits de l'acteur, chacune avec son libellé, son effet, son raccourci et les paramètres restant à fournir ;
- **détenir une référence ne confère aucun droit** : la visibilité est contrôlée à la lecture, et l'autorité à l'action.

Le menu d'un **agent** (`showMenu(@maurice)`) propose :
- **« Ses tickets »** : une page de tickets, chacun avec sa référence, en cours ou terminé, et sa conclusion en une
  phrase ;
- **« Où était-il »** : `agent_timeline {since, until}`, la plage horaire de chaque ticket et son nombre de tours, ses
  homonymes côte à côte ;
- **« Ses homonymes en cours »** : les instances actives, avec la référence de leur ticket.

Le menu d'un **ticket** (`showMenu(#13)`) propose :
- **« Ses tours »** et **« Ses sujets »** : des lectures paginées ;
- **« Sa conclusion »** : la marque de complétion ;
- **« Reprendre l'agent tel qu'il a fini ce ticket »**, seulement si le ticket est terminé : la résurrection.

Rouvrir le menu après un changement d'état fait découvrir les nouvelles actions. Un ancien raccourci ne change jamais
de sens : « reprendre au ticket 13 » vise toujours la marque du 13.

- **Entre deux agents** : un message de `send_project_message` porte la référence du ticket de son auteur. Le
  destinataire ouvre son menu s'il en a besoin, et rien d'autre n'est injecté. Le coût est d'une référence par message,
  quelques tokens. Je propose de généraliser à tout message entre agents.
- **Les homonymes** : à la demande, par « Ses homonymes en cours » ou « Où était-il », pas d'office.
- **Le cache** : les menus sont rendus sur demande, avec un ordre et des références stables, jamais réinjectés à chaque
  tour ; le schéma des outils génériques ne bouge pas. Une poignée de secret (`secret://…`) reste un contrat à part :
  elle désigne une valeur que l'agent ne voit jamais, alors qu'une référence de ticket désigne un objet qu'il peut
  lire.

### 3. La résurrection : un épinglage à la complétion, lu par une vue datée

À la complétion d'un ticket, c'est-à-dire **à la fermeture de sa tâche** (`fermer_une_tache` ; la fin d'un tour, la
ligne `ended`, n'est pas la fin d'un ticket, et une tâche en reçoit plusieurs), l'hôte pose une **marque** dans la
mémoire. Quand la boucle sera en graphe, ce sera dans `TurnEndNode` (G5), au dernier tour. `last_turn` est la dernière
ligne `ended`. La pose est chez archi, dans le cycle de la tâche :
`TicketMark {ticket, agent, completed_at, last_turn: <line_id>, fiches: {nom → revision}, l1: [uuid d'apport]}`. Il ne
copie rien : la marque énumère les versions qui existaient à cet instant. Les tours sont en ajout seul, donc
`completed_at` suffit pour eux. Les fiches sont versionnées, donc la marque garde leur révision.

Ressusciter Maurice au ticket 13, c'est ouvrir une instance avec une **vue datée** : ses lectures de mémoire passent par
un filtre `as_of(mark)`.
- Les tours : `at <= completed_at`.
- Les fiches : à la révision de la marque, ou leur dernière révision antérieure.
- Ce qu'il écrit pendant la reprise va dans un **fork** : une instance neuve, `forked_from` la marque. C'est le
  `record_fork` de ma file. Ses écritures sont signées de la clé du fork, jamais réinjectées dans l'état courant de
  Maurice.

C'est une vue datée sur la base vivante, sans copie et sans base à part : le coût est un filtre par lecture. Je
préfère cette forme à un instantané complet, qui coûterait une copie par ticket et dériverait de la base. Elle ne
demande pas non plus les générations du code. Celles-ci versionnent des lignes physiques par couche, alors que la
mémoire a déjà ses propres versions (les tours en ajout seul, les révisions de fiche). Il suffit de lire « à la date
de la marque ».

Un défaut connu limite ce que voit la vue datée : un apport ou une fiche **effacé** depuis ne revient pas. La purge des
tours, `purge_turns`, devra donc épargner les tours d'un ticket marqué, ou la résurrection les perdra. C'est une
question à trancher.

### 4. Privé ou public (après, non prioritaire) : privé par défaut, et privé veut dire illisible par les autres

Le principe, dit par Lucie : « un agent à toi peut devenir un peu ton journal intime, ton confident, ton ami ; les devs
parlent à peu de monde au quotidien, il ne faut pas qu'ils aient peur de parler à leur agent ; il ne faut pas imposer
le public à tous ».

**Trois niveaux qui se précisent**, privé par défaut :
1. le réglage global de la personne, qui **part sur privé** (privé, public, ou me demander) ;
2. le défaut de l'agent qu'elle assigne ;
3. le choix fait à l'acceptation du ticket, qui l'emporte.

**Une banderole d'invitation**, tant que la personne n'a jamais choisi. Elle reste affichée jusqu'à un premier clic
sur « passer en public » ou « rester privé ». Une fois cliquée, elle ne revient plus, et le choix devient le réglage
global, modifiable dans les réglages. Son texte dit sans culpabiliser :
- ce que « public » apporte : les collègues et leurs agents peuvent s'appuyer sur ton travail, et la résurrection et
  les poignées marchent aussi pour eux ;
- ce que « privé » garantit : personne d'autre dans l'interface n'y a accès, pas même son administrateur, ni les autres
  sessions et agents.

Pour rester vraie, la promesse s'arrête là : un lien « ce que privé ne couvre pas » mène aux deux limites ci-dessous
(le fournisseur du modèle voit le clair ; un administrateur de la machine peut lire pendant la session). Écrire
« personne, jamais » sans ce lien serait une promesse que le produit ne tient pas. L'IDE porte cette banderole, avec
ED.

Le choix est visible sur le ticket. **Seule la personne titulaire** rend public, ou transmet. Le public ne s'impose
jamais par l'équipe, l'orchestrateur ou l'administrateur de l'interface.

**Ce que privé garantit, dans le produit.** Un tour, une fiche ou un apport d'un ticket privé n'est lisible par
personne d'autre que sa titulaire et ses agents sur ce ticket. Cela exclut :
- l'administrateur de l'interface ;
- l'orchestrateur ;
- un autre agent par poignée ;
- une recherche élargie ou d'homonymes, et `own_turns` ;
- une résurrection ouverte par quelqu'un d'autre.

Un homonyme sur un ticket public ne voit pas les tours de ce même agent sur un ticket privé : la visibilité suit le
ticket, pas l'agent. Le filtre est à la lecture, côté hôte.

**Chiffré au repos, par une clé de la personne.** La brique `Secret` (M1) sert telle quelle, à un niveau de plus :
- chaque personne a une **clé de personne**, qui chiffre les clés de données de ses tickets privés ;
- les tours, les fiches et les apports privés sont stockés scellés (`Envelope::seal`), avec pour données associées
  l'adresse de la ligne et le ticket ;
- la clé de personne n'est **pas** la clé maîtresse de l'hôte. Elle est enveloppée par un secret que seule la personne
  détient (une phrase de passe dérivée par Argon2id, ou une clé de son appareil, une passkey ou systemd-creds sur sa
  machine) ;
- l'hôte ne la tient en mémoire que pendant la session de la personne, puis l'efface (`zeroize`). Un `KeyWrapper` par
  personne s'ajoute au `FileKeyWrapper`, sans rien changer à M1.

**La passation d'un ticket privé** ne contient que ce que la titulaire a relu et validé : le ticket, ses livrables, ses
commits et une synthèse. Les tours privés n'y entrent jamais. La synthèse est relue avant de partir, jamais générée et
transmise sans lecture.

**Ce que cela coûte.**
- **La recherche dans un fil chiffré.** Le plein texte et les vecteurs se calculent sur le clair, donc un index en
  clair d'un ticket privé trahirait son contenu. Deux formes possibles :
  - (a) l'index d'un ticket privé est lui-même scellé, et ouvert en mémoire pendant la session de sa titulaire ;
  - (b) pas d'index persistant : la recherche se fait en mémoire sur les tours déchiffrés à la demande.

  Je propose (a) pour les fils longs et (b) pour les courts. Dans les deux cas, la recherche d'un ticket privé n'existe
  que pendant la session de sa titulaire, et un agent ressuscité sans elle n'a pas de mémoire privée.
- **Les sauvegardes** ne copient que des enveloppes : elles sont sûres sans la clé, mais **inutiles si la clé est
  perdue**. Il faut une clé de secours que la personne garde, et rien chez l'hôte.
- **La suppression à la demande** : détruire la clé de personne, ou les clés de données d'un ticket, rend illisible
  tout ce qu'elle scellait, sauvegardes comprises. C'est l'effacement cryptographique. Il est immédiat, sans chercher
  chaque copie.
- **Le temps** : un déchiffrement par lecture de ligne, de l'ordre de la microseconde (XChaCha20-Poly1305). La mesure
  est à faire sur un vrai fil.

**Les limites, dites honnêtement.**
- **Le modèle de langage voit le clair.** Un tour envoyé à un fournisseur (Gemini, Anthropic, OpenAI) part en clair
  chez lui. Le chiffrement protège le stockage, pas l'inférence. Une confidentialité de bout en bout exige un modèle
  local : il faut le dire à la personne au moment de choisir privé.
- **Un administrateur de la machine qui fait tourner l'hôte** (root) peut, pendant la session de la personne, lire la
  mémoire du processus, où sont la clé de personne et le clair, ou remplacer le binaire. Le chiffrement protège contre
  la lecture des fichiers, des sauvegardes et des bases quand la personne n'est pas connectée. Il ne protège pas contre
  un administrateur malveillant pendant sa session. Pour cela, il faut que l'hôte tourne sur sa machine à elle.
- **Les métadonnées restent visibles** : qu'un ticket existe, quand ses tours ont été écrits, combien, et par quel
  agent. Le contenu est scellé, le rythme ne l'est pas, sauf à chiffrer aussi les dates et les comptes, ce qui rend
  `agent_timeline` impossible pour les autres.
- **Ce que l'agent a fait hors de la mémoire** (fichiers modifiés, commits, branches) suit les règles du dépôt, pas
  celles de la mémoire.

## Questions pour Lucie

1. **La purge** : les tours d'un ticket marqué sont-ils exemptés de `purge_turns`, pour que sa résurrection reste
   entière, ou acceptes-tu qu'une vieille résurrection n'ait plus que ses fiches ?
2. **Ce qu'écrit un agent ressuscité** reste-t-il dans son fork, ou peut-il proposer de remonter une fiche dans l'état
   courant, par une carte d'accord ?
3. **La référence de ticket dans tous les messages entre agents** : faut-il la généraliser, comme je le propose ?
4. **Les homonymes** : à la demande, comme je le propose, ou d'office pour certains rôles (un orchestrateur, par
   exemple) ?
5. **Le privé au niveau de la fiche** : une fiche écrite sur un ticket privé est-elle privée en entier, ou peut-elle
   être publique quand elle ne contient que des faits généraux (par exemple « comment on lance les tests ») ? Le
   second cas demande un tri à l'écriture : par l'agent, par le collègue, ou par une carte.
6. **« Me demander »** au niveau global : la question se pose-t-elle à chaque ticket, ou une fois par agent ?
7. **La clé de personne** : une phrase de passe (plus simple, mais elle se perd ou se partage) ou une clé de l'appareil
   (passkey, TPM) ? Et la clé de secours, sur papier ou chez un tiers de confiance ?
8. **Le modèle et le privé** : un ticket privé doit-il pouvoir exiger un modèle local, et refuser un fournisseur
   externe ? Ou le choix privé se contente-t-il d'avertir que le fournisseur voit le clair ?
9. **L'admin de la machine** : l'hôte d'équipe tourne-t-il chez un admin à qui l'on fait confiance (et l'on dit la
   limite), ou faut-il qu'une personne puisse garder son privé sur son propre poste, avec un hôte local ?

## Ordre de réalisation, si c'est retenu

1. La portée `ticket` par défaut, et les rangs 2 et 3 de la mémoire immédiate.
2. Les références d'agent et de ticket, et leur `showMenu`, sur le contrat des objets : « ses tickets », « où
   était-il », « ses tours », « ses sujets ».
3. La marque de complétion et la vue datée en lecture seule (la résurrection sans écriture), puis `record_fork` pour
   écrire depuis une résurrection.
4. Après, et pas prioritaire : la visibilité privé ou public, posée à l'écriture et filtrée à la lecture, puis le
   chiffrement par une clé de la personne.

Chaque lot est rouge d'abord, et accordé avec archi pour ce qui touche l'équipe, les échanges et le rangement des
tours.
