# Le fil ouvert tôt ne montre pas la lecture déléguée

- **État** : ouvert — rouge acquis sur a125b1dea8 ; raccord à coordonner avec Archi
- **Famille** : produit
- **Gravité** : activité déléguée invisible dans une prise IDE alors que les outils exécutent
- **Atteignable en service** : oui, ouverture du vrai fil pendant le démarrage de tâche
- **Touche rag3weaver** : oui, chargement/abonnement de TaskThread et état initial de tâche
- **Pour** : Archi, diagnostic et plus petit raccord partagé ; Banc conserve le témoin
- **Signalé par** : Banc, 3 décembre 2026

Parent : [lecture board et démo métier](2026-12-03-lire-les-tickets-du-tableau-par-les-outils-agent.md).

## Rouge et preuves

Source a125b1dea8, composition métier/live d107 + drainage navigateur borné671c.
Les doubles ont réellement appelé list_tickets, trois read_ticket, list_files et
huit read_file. Le fil natif montre seulement la demande et le report d’ouverture,
« l’équipier attend », aucun appel de l’analyste. Le contrôle DOM renvoie null.
Une lecture externe RO de l’API DU MÊME hôte/projet/tâche renvoie pourtant les
14 lignes outil (deployment_review +13 lectures) dont acteur, run, call et chemin
analyste_deploiement/read_file/evidence/pusher-recopy.log.
La barrière expire ensuite, sans retour autorisé : aucune réussite globale déduite.

Preuves privées PC : ~/.cache/rag3weaver-build/banc-deployability-ide-20261203-a125b1dea8/
model-observations.json, live-thread-external.json, live-poll.json,
navigation-progress.json, guarded-film/, run.log et validation/.
L’hôte jetable était 127.0.0.1:36949, tâche deploiement-instantane,
parent e0d09877b02f, backend tâche 3dfe1a0a338a ; aucun service partagé.
L’API fut lue en verbose avec le jeton synthétique du test, aucun identifiant réel.

## Hypothèse source à prouver

TaskThread ne s’abonne aux événements qu’après obtention de manifest (backend
réel de la tâche). Si la première lecture arrive avant que ce backend soit prêt,
le retour initial peut laisser manifest absent ; aucun abonnement ne relance
alors cette lecture. La prise précédente671c, plus tardive, avait affiché les
mêmes appels et passé cinq contrôles métier, avant un autre refus de clic hâtif.
Ceci est une hypothèse de cause, pas une preuve d’état initial backend=null.

## Fin attendue

Témoin discriminant avec ouverture avant backend prêt, puis démarrage réel :
activité visible sans rechargement correctif injecté par le juge ; API/DOM mêmes
acteur/run/call, isolation autre tâche et capability=false conservées. Reprendre
ensuite la même preuve métier, oracle séparé, film HD, coût réel inchangé.
Aucun contournement par polling du juge, aucun statut métier injecté.

## Reprise Archi — témoin des lectures initiales retardées

Branche `cx-archi-task-thread-bootstrap-03dec-r1`, base exacte `80f119652b37fae5f5595f7d5c4ef33550f92514`, sur luciepc uniquement. ED confirme TaskThread libre ; Banc conserve concession et Navigateur. Le témoin séparé réutilise le montage live existant et retient deux **vraies réponses HTTP** initiales avant la demande. Après vrai read_file et affichage live, il livre ces anciennes réponses avant retour enfant et exige que acteur/chemin/run/call restent visibles. Il conserve les corps initiaux au reçu. Aucun backend=null fabriqué : teammate_files exige une tâche enregistrée. Ce témoin distingue une course de réponses ; il ne prétend pas attribuer rétrospectivement le rouge a125 sans sa première réponse. Publication avant exécution sous poste CPU ; pas de modèle réel ni rejeu métier.

Premier essai 369f5c1b54 : ROUGE 0/1/0, 22.69 s, confinement `validation-09oj942o`. Refus de harnais au contrôle de remontage : le script CDP réarmait les deux retenues à chaque document, empêchant le remontage de finir. Correction de harnais : armer une seule fois dans la session du navigateur. Aucun correctif produit à ce stade ; journal PC `archi-bootstrap-369-red.log` conservé.

Rouge produit exact `bce7b5048a` : 0/1/0 en 2.80 s, confinement `validation-bnjnp64w`, journal PC `archi-bootstrap-initial-red.log`, reçu `archi-bootstrap-initial-red-proof/live.json`. Deux vrais corps initiaux `items: []`, acteur/path/run/call visibles après lecture réelle, puis DOM vide après livraison des anciennes réponses **avant retour enfant**. Causalité de cette course établie, sans attribution rétrospective à a125. Correctif ciblé : numéro de lecture du fil, révocation à changement de page/verbosité et nettoyage des callbacks/timers de flux capturant l'ancienne page/verbosité ; pas de polling ni reload du juge. Le ticket reste ouvert pour qualification et raccord au montage métier.

Qualification bornée du correctif `5d67a7fc4da07a6e299694324d710e767b67821d` : 4/0/0 7.22 s puis profil token-count explicite 11/0/0 54.11 s (`validation-kcfbze44` VERT/nettoyé). Les sept contrôles sans token-count ont refusé leur ingestion avant assertion : recette corrigée, rouge conservé. Rapport [14 Archi](../../rag3weaver-archi/03-12-2026/14-temoin-des-lectures-initiales-du-fil.md), preuves PC `archi-task-thread-initial-proofs-v1`, manifest `3a638e3eb9e7735c1a0458def6fa15f2458e972f4d70664a48e93fdd9b62001d`. Ticket toujours ouvert pour composition métier/intégration, pas de causalité historique a125 déduite.
