# Carte d'accord : projeter la réponse acceptée avant le GET suivant

## État et composition

Code figé edab01db216fd2511e4cd92cd1de8a463f8b725f sur
cx-archi-card-ack-03dec-r1. Branche de preuves distincte
cx-archi-card-ack-preuves-03dec-r1, produit identique au code qualifié.
Base master1a53478e3b ; parents qualifiés ED66efd990ed (merge1dce96b145) et
ownershipf8b31dab7a (merge488216f03d), sans conflit. Les corrections des parents
sont préservées, pas annoncées intégrées du fait de cette composition.

11 succès/0 échec/0 ignoré,69.93s sur ce code, validation-4qngg2f2
VERT/code0/restes[]/nettoyétrue. Les10navigateurs et1FD sont joués explicitement
sous rag3db-native,code,daemon,navigateur,token-count, sans features par défaut,
RUST_TEST_THREADS=1, Cargo-j8. L'attestation exacte de configurations et les
empreintes finales sont consignées ci-dessous après leur résultat.

Aucun rejeu manuel M1, fournisseur réel, service partagé ou opération de file.
L'attestation des parents n'est pas réattribuée à cette tête. Pas de passe lib
entière ou e2e complète d'auteur ni de dépôt/intégration revendiqués.

## Rouge historique conservé, causalité nouvelle séparée

Ticket da6cbbe5be : docs/rag3weaver-archi/tickets/
2026-12-03-une-carte-accord-peut-rester-visible-apres-sa-reponse.md.
M1f4d398ad41 avait refusé2948 « the card goes once answered », carte encore
présente après lecture de step_done. Le témoin des anciennes réponses HTTP
était vert dans ce même train. La trace historique ne donnait pas l'ordre des
ACK/GET : aucune cause exclusive rétrospective n'est affirmée. Son archive
R/archi-card-ack-red-03dec-v1 (R=~/.cache/rag3weaver-build) reste immuable,
manifest e08cdf343ff82d6e95e2a2ddd1ccab7929218f2723d1a5c2d29776cfe8641c28.

Premier essai nouveau d440 : compilation refusée E0425, import Value manquant
dans le harnais ; aucun navigateur jugé. Journal conservé séparément, correction
limitée à l'import serde_json::Value. Ce refus n'est pas un rouge causal.

Premier rouge causal f1b0d49846, TaskThread encore octet-identique à554df :
2 succès/1 échec/0 ignoré,16.54s, validation-tfe_ey0k ROUGE101/restes[]/nettoyétrue.
Les trois fonctions sont publiées avant essai. ACK réel accepted1/consumed1,
les corps GET retenus disent waiting=null et le fil récent est visible ; carte
pourtant active=true/state=open. Les contrôles POST refusé et nouvel accord
restent verts. Journal SHA256
a8a2ee17cd9b9972991d75bf1154cf50a1e1e42f87e0e24efedbf0b74974e6f4,
copié deux hôtes avant correction. Aucun premier rouge effacé ou requalifié.

## Critère discriminant et limites du témoin

Le navigateur retient des réponses GET réelles APRÈS acquisition de leurs corps,
jamais un état JSON inventé. Il consomme l'ACK POST accepté puis lit le vrai
fil récent via le geste de changement de verbosité, indépendant du GET mailbox.
Le fil contient une ligne de fixture, pas une preuve d'exécution de commande.
Le scénario historique de commande approuvée est donc rejoué séparément.

Le premier snapshot juge la carte avant de libérer aucun GET. Les réponses
anciennes contenant l'accord ouvert sont ensuite relâchées et un second snapshot
contrôle l'absence de réouverture, les GET récents restant retenus. Les contrôles
font réellement refuser le POST au serveur (texte vide, aucune réponse forgée)
et gardent un ancien ACK jusqu'à ce qu'un nouvel accord soit déjà affiché.
Aucun sleep ajouté, aucune attente historique allongée, aucun filtrage du témoin
initial. Deux frames de rendu stabilisent l'observation après les barrières.

## Correctif

TaskThread.answer utilise la ligne answer que le POST accepté renvoie vraiment,
avec son identité, reply_to et auteur. Elle est ajoutée au mailbox local si son
id n'est pas déjà présent ; elle ferme uniquement le waiting de l'id répondu.
La carte affiche ainsi sa vraie fermeture/auteur avant le GET suivant. Un refus
ne ferme rien ; un ancien ACK ne cache pas une nouvelle question distincte.

Les GET commencés avant cet ACK sont invalidés dans le même garde de génération
que les réponses HTTP dépassées. Un contexte de page protège le résultat d'un
POST encore en vol lors d'un changement de tâche ou démontage. Le GET réel reste
relu après l'ACK ; aucun faux accord, marque persistante ou suppression d'histoire.

useAnchor/Thread.tsx sont octet-identiques au pin ED66, ainsi que ses3témoins.
Le registre du propriétaire de fixture reste f8b. Le bundle canonique est
régénéré avec les sources composées et contrôlé octet pour octet ; app.js
SHA256a0813f982afcbb0a3d0afeaeb2af072f959fe0e27444ef0281b7281165ca8b58.
CSS981c7362d77ab91ab9bcd5017a582758b5a4319654b38748d1a1936f882a9ed9
et worker c2c3411364be64e42f5d6480ff79a7af6238289550fd79aec68de3a3fc6391ac
restent inchangés. npm ci hors ligne sur le lock ; aucune dépendance modifiée.

## Onze témoins exacts

- Les3nouveaux answer_ack : ACK accepté/GET tenu/fil récent, POST refusé,
  ancien ACK après un nouvel accord ; même source de témoins que le rouge f1b0.
- late_mailbox_reply::a_late_mailbox_reply_never_reopens_a_closed_approval.
- teammate_tests::the_page_of_a_task_follows_its_teammate_and_answers_its_approval.
- ide_card_tests::the_page_of_a_task_shows_the_card_from_its_opening_to_its_closing.
- Les3hive_anchor_tests d'ED, inchangés.
- hive_task_thread_tests::a_tasks_page_shows_its_mailbox_as_a_thread_and_the_editor_sends_an_instruction.
- teammate_tests::witness_hosts_close_their_bases::a_witness_host_closes_its_bases_when_its_witness_ends.

## Reprendre

WT privé deux hôtes ~/git_workspaces/archi/03-12-2026-card-ack ; PC détaché sur
le code edab ; tablette sur sa branche de preuves. Target unique session
R/archi-witness-close-02dec-target, adopté par la garde après quiescence sans
purge manuelle. Poste cpu32G/confineur/timeout pour toute passe, lib épinglée
rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF.

Mémoire averti du rouge causal puis des11verts, sans GO de rejeu M1. ED a confirmé
TaskThread libre et reçu la traçabilité de l'union ; aucune édition concurrente
useAnchor ou L1. Ticket ouvert jusqu'à intégration vérifiée ; aucune opération de
file, retrait de ressources ou clôture anticipée. Toute repose apportant du code
ou attestation d'une autre tête reste soumise à la procédure du pousseur.

## Attestation exacte et paquet final

Sur edab01db216fd2511e4cd92cd1de8a463f8b725f, arbre propre, sous-module
initialisé : CHECK_FEATURES VERT9/9, code0. Journal PC
R/archi-card-ack-edab-features.log,
SHA256ddf443ca91beadd0910bc3dfbaa35df964e466b155a2078ed3b27744ec666a4d.
Les11exacts : e8a7f3316857f0e76818c59df234d107bcd6b3f17eec14cc54614140a356b8d0.

Archive45 fichiers locale R/archi-card-ack-proofs-v1, copie PC
R/archi-card-ack-proofs-copy-v1, réhash intégral0écart. Manifest SHA256
485b5f0b1304facb00fb42221a34380cec9e6d2cc3a46486fcdfa2bd065bfb6d.
Journaux bruts/codes,3portées (compilation/causal/vert),9détails de configurations,
sources exactes, bundlecheck et audit de protection sont conservés hors target.
Le répertoire de la trace historique M1 n'est pas réécrit.

protected.json confirme : Thread.tsx et les3témoins d'ancre identiques à66,
CSS/worker identiques, arbre Rust/src ENTIER identique entre premier rouge causal
f1b0 et code corrigéedab. Le changement de produit après ce rouge se limite à
TaskThread.tsx, app.js et bundle.json ; aucune assertion ajustée au correctif.

Source de produit et branche source restent gelées ; cette publication de preuves
ne leur ajoute aucun code. Mémoire reçoit le SHA qualifié et les limites ; ED reçoit
la confirmation de préservation de ses primitives. Aucun GO d'intégration ou de
rejeu M1, aucune mutation de file. Le ticket conserve son état ouvert jusqu'à
atterrissage et ascendance vérifiés, selon le mandat et la procédure.
