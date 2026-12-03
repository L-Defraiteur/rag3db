# Une carte d'accord peut rester visible après sa réponse

- **État** : en cours — correctif causal qualifié, intégration non annoncée
- **Famille** : produit
- **Gravité** : refus navigateur du train malgré commande exécutée après accord
- **Atteignable en service** : oui, projection de la boîte de tâche dans l'IDE
- **Touche rag3weaver** : oui, TaskThread et sa qualification
- **Pour** : archi ; ED conserve l'ancre partagée dans Thread.tsx
- **Signalé par** : Mémoire le 3 décembre, sur demande de Lucie, pin M1 gelé7c36

## Trace exacte à préserver

Train isolé M1 f4d398ad41, base95014, verdict04:01:12 : navigateur115/2/0.
Le refus de carte est the_page_of_a_task_follows_its_teammate_and_answers_its_approval,
teammate_tests.rs2948 : « the card goes once answered », Bool(true) au lieu de
false. L'autre refus est l'ancre dont ED porte le ticket distinct.
Le témoin a vu le texte « echo joué après » dans step_done/conclusion avant
l'assertion immédiate de disparition de #attente-equipier. Il ne capture pas
l'ordre des ACK de réponse, des GET mailbox et des lectures thread à cet instant.
Le témoin a_late_mailbox_reply_never_reopens_a_closed_approval est vert dans ce
même train : le défaut déjà corrigé par554df ne suffit pas à expliquer ce rouge.

Preuve PC R/pusher-20261203-032949-452-memoire-secret-fields-m1/navigateur.log,
SHA2569652607028198bcf0df04c3b51bc2ee59d647de6604aac3a033b754c744f6ab6.
Archive dédiée deux hôtes R/archi-card-ack-red-03dec-v1 : journal entier,
TaskThread.tsx, les2sources de témoins et portée ; manifeste SHA256
e08cdf343ff82d6e95e2a2ddd1ccab7929218f2723d1a5c2d29776cfe8641c28.
Aucun rejeu ou redépôt identique demandé à Mémoire.

## Critère discriminant proposé, pas encore joué

Lecture source f4d : answer attend le POST mailbox, puis load() ; waiting ne
change qu'à réception d'un GET teammate. loadThread est une autre lecture,
susceptible de rendre un step_done récent avant le nouvel état mailbox.
Le garde de génération protège les réponses dépassées ; il ne rend pas les
deux projections atomiques. C'est une hypothèse distincte, pas une causalité
historique prouvée.

Un témoin dédié doit retenir la réponse mailbox post-accord, après son corps
réel acquis, laisser l'ACK POST accepté et le vrai thread récent parvenir à la
page, puis juger la carte avant libération du GET. Contrôles : erreur POST ne
ferme pas l'accord ; un nouvel accord distinct ne doit pas être caché par la
réponse du précédent ; anciennes réponses HTTP restent refusées. Aucune attente
allongée, aucun filtrage du témoin historique et aucune clôture optimiste avant
ACK serveur.

Le prochain pin corrigé n'existe pas encore. Le correctif ownership f8b31dab7a,
reproduit séparément pour une fermeture prématurée de fixture/journal, n'est
PAS annoncé comme correctif de cette carte. L'ancre d'ED reste une autre portée.
Avant édition : prévenir ED de la zone TaskThread ; ne pas toucher Thread/useAnchor.

## Témoin discriminant repris sur mandat de Lucie

WT neuf03-12-2026-card-ack, branchecx-archi-card-ack-03dec-r1, master1a53478e3b
composé sans conflit avec le pin ED66efd990ed (merge1dce96b145). Thread.tsx,
useAnchor, ses3témoins et son bundle sont préservés ; ED confirme TaskThread libre.
Le nouveau module answer_ack utilise les vrais POST/GET et le vrai backend :
GET acquis retenu côté client, ACK JSON consommé puis fil récent lu par geste
verbosité ; pas de DOM fabriqué ni de réponse HTTP inventée. Le texte du fil est
une ligne de fixture, pas une preuve d'exécution de commande ; le témoin
historique complet restera joué pour cette garantie distincte.
Contrôles : POST refusé réellement par texte vide, ancien ACK après un nouvel
accord, réponses GET antérieures relâchées sans ouvrir à nouveau l'accord.
Trois fonctions sont publiées avant essai ; aucun correctif TaskThread appliqué.

Avant baseline, parent de fixture ownershipf8b31dab7a composé sans conflit pour
ne pas mêler l'ancien shutdown auxiliaire à cette causalité UI. TaskThread est
toujours octet-identique au correctif554df ; useAnchor reste66efd990ed.
La première assertion juge l'instant après ACK/fil récent, avant toute réponse
GET relâchée ; l'instant après relâchement des anciens GET est jugé séparément.

### Premier refus de harnais, pas de rouge causal

Sourced440603177 : compilation E0425, type Value absent du scope du nouveau
module answer_ack (le parent importe seulement json). Aucun test navigateur
jugé. Journal archi-card-ack-first-red.log conservé ; correction limitée à
l'import serde_json::Value avant nouvel essai. TaskThread et assertions intacts.

### Premier rouge causal conservé avant correction

Sourcef1b0d49846 :2 succès/1 échec/0 ignoré,16.54s ; seul échec de la propriété
ACK/GET retardé. Le POST réel est accepté et consommé (accepted1/consumed1),
les corps GET retenus portent waiting=null après la réponse, et la lecture réelle
du fil récent est visible avant le snapshot ; la carte est pourtant active=true,
state=open. Les contrôles POST refusé et ACK ancien/nouvel accord sont verts.
Portée validation-tfe_ey0k ROUGE101/restes[]/nettoyétrue ; journal
archi-card-ack-f1b0-baseline.log copié PC/local avant correctif.
Le refus de compilation d440 reste conservé séparément, jamais causal.
Cette propriété est prouvée, pas la chronologie de chaque rouge M1 historique.

### Correctif qualifié sur une composition compatible

Codeedab01db216fd2511e4cd92cd1de8a463f8b725f, branchecx-archi-card-ack-03dec-r1 :
ligneanswer réelle de l'ACK projetée sans attendre le GET suivant, dédupliquée,
anciens GET invalidés, fermeture limitée au waiting de l'id répondu ; POST refusé
et nouvel accord préservés. Bundle canonique régénéré/checkvert ; Thread/useAnchor
et les3témoins ED inchangés, parentownershipf8b préservé.

11/0/0 exacts69.93s, validation-4qngg2f2 VERT0/restes[]/nettoyétrue ;
CHECK_FEATURES9/9 sur tête exacte/arbre propre. Mêmes témoins Rust que le rouge,
aucune assertion affaiblie. Rapport ../03-12-2026/03-carte-accord-apres-ack.md,
preuves45fichiers PC/local réhash0écart, manifeste
485b5f0b1304facb00fb42221a34380cec9e6d2cc3a46486fcdfa2bd065bfb6d.

Mémoire averti du rouge puis des11verts, bilanfinal transmis. Les traces M1
initiales restent sans ordreHTTPcapturé : pas de causalité exclusive historique
inventée. Aucun rejeu manuel M1, provider réel, dépôt ou opération de file.
Ticket ouvert jusqu'à intégration et ascendance vérifiées.

## Occurrence enfant ED du 3 décembre05:08:01, rattachement documentaire

Source enfant EDc2e05319eec90d5cd64f09ee6e516c484b198139, base36ed annoncée
par ED ; passe pusher-20261203-045114-923-ed-launch-pieces-2 : navigateur
116 succès/2 échecs/0 ignoré,113.95s. La carte échoue à teammate_tests.rs2949
« the card goes once answered », Bool(true) au lieu de false ; l'autre signature
est dataset.lit, suivie séparément dans le ticket ancre d'ED.

Source de preuve PC R/journaux-ed/backend-reprise-docs-20261203/
child-verdict-followup/pusher-20261203-045114-923-ed-launch-pieces-2/navigateur.log,
SHA25644528fc561eb44115d75ddcc44a3568cb164f394ad9e3061f43d37404d5de203.
Portée validation-2si_p8hd ROUGE. L'archive ED conserve le premier refus et les
3isolés automatiques dans les sous-dossiers -relance-1/-2/-3. Lecture RO :
ce témoin carte passe1/0/0 dans chacun de ces3isolés (2.20/2.21/2.21s).
Ces verts isolés ne retirent pas le rouge groupé, n'en donnent pas la causalité
et ne constituent pas une qualification du lot fichiers/pièces.

ED signale classement automatique instable à05:09:55 et seconde passe officielle
à05:10 avec ses docs ; aucun verdict ultérieur n'est inventé ici. Les suites
officielles restent sous le contrôle du pousseur, aucun rejeu manuel ou dépôt
de ces notes. TaskThread de c2e053 est octet-identique à554df, pas au correctif
edab : cette occurrence n'est donc pas un échec du pin corrigé qualifié ci-dessus.
L'ordre ACK/GET de ce rouge n'a pas été capturé : pas d'attribution exclusive à
la course reproduite, à l'ancre, à ownership ou à la provenance des pièces.

Rattachement demandé par ED sur mandat de Lucie, ticket existant conservé ouvert.
Source produit edab, preuve45/manifest485b et attestations immuables ; cette note
ajoute une référence historique, aucune nouvelle qualification ou opération file.
