# Une attente de question perdue au redémarrage doit être dite

- **État** : en cours, deux rouges observés sur b2ed5c5986, correction préparée avant qualification verte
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

Prépublication4539e9e877 puis sélection des sous-processus renforcée b2ed5c5986,
avant tout calcul. Rouge réel sur b2ed5c5986fceced085b44ea5816db214f23e1dc :
0PASS/2FAIL/0ignored en0,79s. Causes exactes : error_kind absent (null au lieu
de lost), puis identité publique #q@1 réutilisée par le nouveau processus.
Archives à luciepc `~/.cache/rag3weaver-build/journaux-tty/2026-12-03-question-restart-red-b2ed/`,
log complet/charge copiés avant le correctif ; portée validation-tcby_lkm.
SHA witness.log c2fc0c38c72f1bcb38864db8ebd8181737a8d1ab78e48d91bd18fcad85ed54e3.

Correction : préfixe public aléatoire propre à l'appel, généré avant de lancer
le graphe, avec la primitive existante new_token utilisée seulement comme
générateur d'identité ; la correspondance garde la poignée interne numérotée
pour répondre dans le registre. Aucun secret utilisateur lu ou modifié. Pas de
nouvelle persistance. Le statut lost qualifie l'absence de continuation courante,
pas une connaissance durable de la raison exacte ; les autres causes possibles
restent dites dans l'erreur. Le ticket de reprise du run reste ouvert.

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
