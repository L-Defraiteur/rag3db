# Reprendre les runs à questions après redémarrage

- **État** : ouvert, suite Qc après la classification des questions expirées
- **Famille** : produit
- **Gravité** : planification ; perte de continuité d'un run en attente au redémarrage
- **Atteignable en service** : oui, un outil pose une question puis l'hôte redémarre avant la réponse
- **Touche rag3weaver** : oui, registre des runs, questions et reprise de l'hôte
- **Pour** : tty, coordination avec les propriétaires de la persistance et de l'hôte
- **Signalé par** : rapport tty du 2 décembre, sections « Ce qui est en cours » et « Tickets », repris à la demande de Lucie

## Contrat et point de départ

Le 3 décembre, le lot expiration est atterri (PR1205,91c653ff2d). Lucie demande
le point suivant : diagnostic au redémarrage sur hôte jetable, sans confondre
ce résultat avec une reprise du run. Lot partiel suivi par
docs/tty/tickets/2026-12-03-une-attente-de-question-perdue-au-redemarrage-doit-etre-dite.md.
La continuation d'appel reste volatile ; ce ticket de reprise durable reste
OUVERT même après les futurs verts du diagnostic et de l'identité publique.

La première qualification vise les continuations de `/call` et la route
`/questions/answer`, réellement utilisées par l'appelant MCP. La boîte d'une
tâche (`BusQuestionBox`) et son affichage « Depuis ta dernière visite » sont
d'autres consommateurs : ils ne reçoivent pas cette nouvelle poignée publique
d'appel, et ne sont pas déclarés qualifiés par ces témoins. Avant de reprendre
une tâche persistée, relier aussi sa question à l'occurrence de son run, sans
donner une ancienne réponse à une nouvelle occurrence du compteur interne.

Qc exige qu'une question dont l'attente n'est plus connue après redémarrage
soit explicitement dite perdue. Un tel diagnostic ne reprend pas le run :
la reprise durable est une capacité distincte à qualifier, sans ressusciter une
ancienne poignée pour lui donner la réponse destinée à une nouvelle question.

Étudier les primitives existantes de journal, identité d'occurrence et reprise
avant de définir un second stockage. Préserver les réponses et leurs sources,
la tâche, le backend et les déclarations nécessaires, ou refuser explicitement
la reprise si ces préconditions ne peuvent pas être établies.

## Preuves attendues et fin

Un témoin sous vrai hôte éteint puis rouvert avec la même persistance doit
distinguer la question perdue, une question neuve et un run réellement repris.
Rouge sur SHA figé avant correction, puis vert ; aucune réponse tardive donnée
à une autre occurrence. Les mécanismes de persistance et le coût doivent être
relus avant implantation. Aucun changement de service de Lucie ni ancienne
autorité de test réactivée par ce ticket.

La classification d'une expiration sans réponse/default a son propre ticket ;
son vert ne clôt pas celui-ci. À clôturer seulement avec la preuve de reprise
ou une décision explicite de remplacer ce travail.
