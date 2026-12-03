# Une attente de question perdue au redémarrage doit être dite

- **État** : en cours, témoins de redémarrage à prépublier avant correction
- **Famille** : produit
- **Gravité** : réponse fausse ; une attente absente est un refus générique, et les numéros de questions repartent au début du processus
- **Atteignable en service** : oui, un appel MCP pose une question puis l'hôte redémarre avant la réponse
- **Touche rag3weaver** : oui, daemon_host/call_questions et ses routes de réponse
- **Pour** : tty
- **Signalé par** : suite Qc du rapport du 2 décembre, reprise demandée par Lucie le 3 décembre

## Diagnostic et frontière

Les continuations mpsc de call_with_questions sont en mémoire, indexées par le
registre de l'hôte. Après redémarrage, la réponse reçoit un refus générique ;
aucune continuation n'est reconstruite. Les jetons internes Entry.id sont un
AtomicU64 initialisé à1 dans chaque processus : un vieux #q@1 ne doit jamais
pouvoir répondre à une question neuve d'un autre démarrage.

Le journal existant conserve les runs terminés, pas la continuation d'un run
encore suspendu. Ne pas le transformer en un faux moteur de reprise. Ce lot
doit seulement dire l'attente perdue (error_kind=lost, resumed=false) lorsqu'elle
n'est plus résoluble dans cet hôte, et empêcher la réutilisation de la poignée
publique. Le refus reste explicite sur ses autres causes possibles : attente
déjà terminée, expirée ou inconnue ; il n'invente pas un historique durable.

Composer l'identité d'appel externe et l'identité de question interne ; garder
le contrôle de la question propre au minuteur et au registre. Le générateur
d'identifiants aléatoires existant peut fournir une identité opaque d'appel ;
cela ne lit, ne modifie et ne renouvelle aucun jeton d'authentification réel.
Aucun second stockage, protocole de reprise ni migration des données dans ce lot.

## Témoins et fin

Deux vrais processus de test successifs avec les mêmes répertoires jetables :
le premier pose une question et se termine avant la réponse ; le second rouvre
le backend et une session neuve. Deux témoins : refus explicitement perdu/non
repris ; une nouvelle question a sa propre identité et une réponse à l'ancienne
ne la ferme pas. Une nouvelle réponse valide doit encore reprendre la nouvelle.
Pas de faux redémarrage en gardant les compteurs d'un même processus.

Les témoins sont prépubliés, poussés, puis vus rouges sur SHA figé avant fix.
Vert sans skip, régressions questions, attestation et dépôt au pousseur ensuite.
Hôtes et processus exclusivement jetables, aucun service réel de Lucie touché.
A2 est conservé intact en file. La reprise durable du run demeure OPEN dans
docs/tty/tickets/2026-12-02-reprendre-les-runs-a-questions-apres-redemarrage.md.
