# L'attente d'index d'un pas : synchrone sous six secondes, une notification au-dessus

- **État** : ouvert, le 16 novembre 2026 ; à faire par Codex (passation d'archi).
- **Famille** : produit
- **Pour** : archi (passation à Codex)
- **Gravité** : confort : Lucie ne veut pas être re-notifiée à chaque changement que l'agent cause lui-même.
- **Atteignable en service** : non, à construire.
- **Touche rag3weaver** : oui
- **Signalé par** : Lucie et c7, point 7 de la vision du 15 novembre

## Ce qu'il faut faire

La conception : `docs/rag3weaver-archi/15-11-2026/12-conception-l-attente-d-index-du-pas.md`. Le
contrat de recherche est sur master (`8b7686025e`) : `crate::catalog::retard::Lag::estimate(&cell)`
et `Lag::wait_caught_up(&cell, deadline)`, seuil `manifest.search.index_wait_s` (6). La part à faire
est le pas : sous le seuil, attendre en silence ; au-dessus, répondre `index not ready, about N s` et
**une seule** ligne de l'hôte à l'index prêt ; rien pour les réindexations des écritures du pas.

## Comment le prouver

Les trois témoins de la page, avec une estimation fournie par le témoin. Passe comme le plafond, plus
`e2e_lectures`.

## Taille et blocage

1 jour. Aucun (le contrat existe).


## Premier index demandé par une tâche, précision de Lucie du 4 décembre

Le TTY a bien reçu un succès RepoIndexed sur le flux du dépôt. À la lecture avant la demande manuelle suivante, aucune ligne ne figurait dans la boîte de la tâche après ce succès. Le suiveur du premier index publie sur repos. L'ancien témoin de l'atelier qualifie explicitement une ligne d'interface invisible au modèle. Ce cas diffère du rattrapage IndexReady d'une vue et du résultat consulté via show_progress.

Pour un premier index lancé par une tâche, conserver l’identité de la tâche demandeuse et de l’exécution. À la fin effective, lui adresser un seul message de fond avec le résultat et les compteurs connus. Réutiliser le réveil de la boîte des commandes de fond. Si le tour précédent est fini, le message ouvre un tour. Si un tour est actif, sérialiser la livraison. Consigne souhaitée « Informe l’utilisateur du résultat. Si rien ne demande une action immédiate, termine ce tour. » Un échec ou un résultat partiel doit être annoncé comme tel. Aucun réveil par pourcentage, pour une réindexation ordinaire ou pour une tâche arrêtée.

Le témoin doit finir le premier tour avant la fin d'un index réel miniature, constater la livraison au bon agent puis une seule réponse visible et la fin du second tour sans relance humaine. Contrôler un second abonné IDE, une autre tâche, un doublon de fin, une réouverture et un arrêt avant livraison. Aucun réveil rétroactif de la session de Lucie.


## Reprise Archi — 4 décembre, témoin de réveil

Base coordonnée `800c948947` (code `89ed84d8f0`), projection des compteurs préservée.
Branche `codex/archi-first-index-wake-witness-04dec`, worktree PC
`/home/lucied/git_workspaces/archi/04-12-2026-first-index-wake`.
Témoin natif publié avant exécution : vrai premier index miniature retenu dans
l'embedder local, premier tour terminé avant libération, fin RepoIndexed puis
attente d'un seul second tour et de son message. Deux abonnés IDE. Modèle Callback
uniquement ; aucun correctif du suiveur. Arrêt au premier rouge ; arrêt utilisateur,
doublon/reprise et autre tâche restent à qualifier ensuite, sans vert anticipé.

Premier exercice sur `91ba1d2513` : compilation ROUGE101/E0283, ambiguïté
`name.into()` ligne83 du témoin. Aucun juge exécuté, aucun défaut produit établi.
Arrêt sans correction ni relance ; preuves PC `validation-i_p_inxy`, restes[]/nettoyé.
Voir [rapport du témoin](../04-12-2026/10-premier-index-reveil-temoin.md).
Le ticket reste ouvert ; correction minimale du harnais identifiée dans le rapport.

Exercice unique après E0283, source `3297d4c0a2` : 0/1/0 en19,04s,
`validation-a6x7cw6z` ROUGE101/restes[]/nettoyé. Premier tour clos avant
RepoIndexed(ok,2fichiers/2symboles), reçu identique par deux abonnés IDE ;
aucun verdict en boîte de la tâche ni second tour après10s. Limite harnais :
Callback sans texte utilisateur, premier ended « l'agent n'a pas répondu » ;
ce n'est pas encore la preuve du parcours normal. Arrêt sans correction runtime
ni rejeu. Suite de fixture demandée : 15fichiers autonomes + vraie réponse visible
avant step_done (done seul exclu), barrière conservée ; non appliquée après rouge.
Chronologie, SHA et preuves au rapport10 lié ci-dessus.

Reprise autorisée du seul témoin : 15 petits fichiers Rust générés en tempfile,
barrière inchangée. Callback produit maintenant une vraie réponse textuelle avant
step_done. Avant libération : une réponse réelle en boîte (report teammate),
step_done réussi, ended présent, aucun answered_nothing. Si le second tour est
atteint : réponse textuelle de résultat unique en boîte + clôture normale, pas
seulement done. Preuve intermédiaire persistée avant le premier assert de normalité.
Publication avant exercice unique ; anciens rouges intacts, runtime inchangé.

### Rouge discriminant avec premier tour normal

Témoin renforcé publié `23a4ea5993`, exercice unique : **0/1/0**,17,63s,
`validation-nrimr881` ROUGE101/restes[]/nettoyé.15fichiersRust autonomes.
Avant barrière libérée : vraie réponse en boîte unique, step_done réussi,
ended « fait sans plan », aucun answered_nothing. Après : RepoIndexedid102
(ok,15fichiers/15symboles) reçu par les deux abonnésIDE.
**Premier invariant manquant : aucun verdict dans la boîte de la tâche**,
pas de ligne background/message ; aucun tour2 après10s.
Le défaut de livraison est isolé sur cette séquence normale ; réponse/clôture
du tour2 NON ATTEINTES, reprise/arrêt/autre tâche non qualifiés.
Arrêt sans runtime ni nouveau run. Rapport10 contient chronologie et hashes ;
anciens rouges inchangés. Ticket reste ouvert.

Précision Lucie/C7 `018aeb0eb1dda3160543a460ace605aa664a1fe5` relue après
le verdict23a4 : une fin sans réponse ne vaut PAS arrêt utilisateur et doit
recevoir le verdict également. Aucune exception déduite du rouge3297. Les
exercices3297(2fichiers) et23a4(15fichiers) ne sont pas une comparaison causale.
Comparaison contrôlée à faire : mêmes15fichiers/hôte/barrière/scénario, seule
réponse du premier tour variable ; traces séparées verdict→boîte→nouveau tour→
avis effectif→clôture. Dans23a4 : absence en boîte mesurée, absence de nouveau
tour mesurée, avis non atteint ; aucun défaut d'affichage démontré. Tour actif
et stop explicite restent des contrôles distincts. Aucune nouvelle passe
engagée après ce compte rendu du premier invariant manquant.

Seconde moitié15/15 autorisée après recoupement23a4 : premier texte du double
omis, précondition exige ended muet réel/answered_nothing, zéro réponse initiale.
Même fixture15, barrière, embedder, abonnés, délai, produit et mesures ; réponse
du second tour reste inchangée, contrôle de sa normalité porte seulement sur ce
tour.23a4 non rejoué. Publication avant un seul exercice, pas de produit modifié.

Comparaison15/15 terminée, référence23a4 non rejouée. Variante muette633274e3c5 :
0/1/0,17,78s,validation-3rs7y8enROUGE101/restes[]/nettoyé. Premier ended
muet attesté avant barrière libérée ; RepoIndexedok15/15 reçu2abonnés.
Même premier invariant manquant que23a4 : aucun verdict en boîte, aucun réveil ;
avis effectif NON ATTEINT. Pas d'exception pour fin muette ni causalité exclusive.
Provenance entrée :request f9e3d19c530b/index-requester:0,runagent-1a242411810-0 ;
indexgraph-1a2424119a0-2 sous backendindexé,parent/stepnull. Recoupementsource :
suivi ne porte que backendindexé et quoi(worktree/depot/branche), pas destinataire
tâche/exécution ; publicationrepos seule. Rapport10 contient comparaison complète
et hashes. Aucun runtime ni nouvelle passe ; suite produit à reprendre séparément.

### Raccord produit après comparaison contrôlée

Archi porte réception du verdict ; Recherche porte identité racine/nom des
manifestes dans attach_with, réservation recoupée sans mélange des branches.
Destinataire capturé depuis backend appelant validé au registre de tâches + run
de chat actif, ouverture_ms et curseur de boîte ; aucune identité fournie par
le modèle ou le dépôt. Reçu de fin par exécution gardé sous Hosted, abonnement
avant/après fin avec dédup tâche/ouverture/run, compatible index parti à ouverture.
Le flux repos et les compteurs restent publiés comme avant. Livraison réutilise
post_to_teammate background/message et sa sérialisation ; append conditionnel
partage le verrou d'écriture des stops. Instruction fixe du runtime ; verdict
JSON déclaré données, pas instructions. Aucun abonnement sur ouverture spontanée.

Témoins préparés sur même fixture15 : clôture normale, muette, stop explicite,
tour actif retenu dans son vrai Callback ; autre tâche ouverte sans destinataire,
abonnements et finish doublés pour idempotence, compteur de Callbackconcurrents.
Publication avant qualification ciblée séquentielle arrêt sur premier rouge.
Aucun provider/Sairen/file/déploiement, anciens rouges inchangés.

### Raccord ciblé qualifié99aed72be9

Source `99aed72be969a57b5b531111c3da63b4075a05e4` :4casnatifs1/0/0chacun
(normal,muet,stop,touractif) +2régressions existantes1/0/0chacune,6juges/6invocations.
Verdict réel en boîte une fois puis avis textuel et clôture pour normal/muet ;
stop explicite aucun réveil, autre tâche inchangée, doublons du reçu sans ajout,
touractif séquentiel/picCallback1. RepoIndexed15/15 préservé aux2abonnés.
Confinements a0m4sw28 et5x_glozp VERT0/restes[]/nettoyés.
Voir [rapport11](../04-12-2026/11-verdict-du-premier-index-dans-la-tache.md),
manifest50localSHA cf6a78c0c9426cc8076c9f3314d1ccdc6fb2c13da089649411257fd8bb568484.
Anciens rouges inchangés. PasF9/global/navigation/provider/dépôt/intégration.
Ticket ouvert : réouverture pendant index, reprise après arrêt hôte, erreurs
stockage/verdicts partiels et autres portes d'index non qualifiées séparément.

### Revue Archi du contrat d'identité — 4 décembre

ED4d3a50ab88/rapport20 et Recherche51a09843ce relus, produitb5b19/Archi99aed
recoupés sans composition ni essai. Accord borné : champ optionnel index_origin
(version/execution_id/observed_at_ms/target=label,root,context,git observés),
index mutable séparé. Capture unique avant lancement dans lancer_sur (y compris
reprise à ouverture), corrélation au journal accepté, carte/show_progress relisent
la même origine ; pas de nouveau Git côté carte. Persistance interne et lecture
sans ouverture requises pour réouverture, null si absence d'instantané.
HEAD observé au lancement ≠ commit effectivement indexé ; indexed_tree est
une métadonnée de publication relevée en fin, pas une preuve de source figée.
Bloquants : capture/transport/persistance manquants aux pins relus, aucun pin
composé qualifié ; SCP sans utilisateur reste à Recherche. Archi garde le
suiveur/stockage/lien d'exécution, ED carte/projection, Recherche producteur
canonique/résolution. [Revue12](../04-12-2026/12-contrat-identite-du-lancement-pour-la-carte.md).
Aucun changement runtime, composition, test ou file dans cette revue.
