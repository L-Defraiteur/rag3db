# Reprise lucivy — 2 décembre, après le départ des sessions

Lecture de la passation orchestration03 sur origin/master et du rapport lucivy01,
sections Reprendre/En cours/Tickets. La nouvelle instruction de départ de Lucie
remplace le STOP de novembre et la pause annoncée dans l’historique.

## Dépendances et lots préservés

Lecture luciepc queue/log/landed : red-then-green est toujours en file,
ec3feb40554f149ef957b93ea439419c6267e29f ; aucune redéposition ni mutation.
Rag3weaver4.6.0 a atterri par PR1133,89ed455687a0773f8295056fc7a82f4a67942baf,
ancêtre de origin/master ; Cargo y dépend réellement de lucivy4.6.0.
PR logo74 encore ouverte avec21SUCCESS/1IN_PROGRESS, aucune fusion ni rejeu.
Lots Claude lazy-writer-and-budget et readme-logo laissés intacts.

## Premier travail : configuration perdue à la réouverture

[Ticket clos](../../tickets/closed/2026-12-02-la-reouverture-perd-le-budget-et-lecrivain-paresseux.md).
Ancien journal t.out : trois rouges identiques sur54a7cf4 à la réouverture.
Diagnostic AVANT rejeu : from_stored_json filtre lazy_writer/writer_threads/
writer_heap, oubliés dans les clés reconnues ; ils deviennent None.

Témoin supplémentaire poussé d03a99694b777edc139d479ebb11549b481fb4d0.
Rouge réellement acquis à luciepc sous poste cpu,32G,4jobs,timeout900 :
1PASS/2FAIL/0ignored ; réouverture prend le verrou et config perd lazy_writer.
[Bruts conservés](preuves/lazy-writer-resume/SHA256SUMS.md).
Correction88b6f40 : ajouter les trois clés au filtre existant, sans relâcher
les configurations utilisateur. Pas de nouveau mécanisme de création writer.

PR75 brouillon : https://github.com/L-Defraiteur/lucivy/pull/75.
Même suite test_lazy_writer en attente dans la file poste CPU au moment
de cette note ; aucun résultat vert supposé, core/clippy et CI restent requis.
Aucun tag, changement de version ou publication.

## Reprendre

- Source tablette : /home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume,
  branche cx-lucivy-lazy-writer-resume-20261202, correction poussée88b6f40.
- Miroir luciepc : même suffixe, HEAD détachée sur le correctif, propre.
- Target existant : ~/.cache/rag3weaver-build/target-lucivy-session,26G avant
  compilation ; pas de purge ni nouveau target. Vérifier plafond32G avant suite.
- Preuves/scripts : ~/.cache/rag3weaver-build/lucivy-paresseux/resume-20261202.
  Ne pas réutiliser t.sh historique (trois rejeux automatiques et log filtré).
- Docs : /home/lucied/git_workspaces/cx-lucivy-resume-docs-20261202,
  branche cx-lucivy-resume-docs-20261202 ; passer au pousseur pour atterrissage.

Suite : finir le témoin vert épinglé, puis core/clippy adaptés, diagnostiquer
chaque rouge avant rejeu. CI entièrement verte avant fusion ; publication
seulement au mot de Lucie. Les attentes réservées à Lucie restent inchangées.


Suivi indépendant pendant attente CPU : ticket LockBusy déplacé vers
../../tickets/closed/2026-12-02-lockbusy-au-revert-par-un-enfant-forke.md ;
PR73 ancêtre de v4.6.0/main d14215e, release GitHub publiée vérifiée,
rag3weaver4.6.0 effectivement atterri1133. Pas de rejeu/publication.


## Résultat après correction

Même suite test_lazy_writer réellement verte sur
88b6f40f9d8c48e32082c0f5f1c0279c61b8a017 :3PASS/0FAIL/0ignored,rc0,1.13s.
Budget/persistance des trois clés/réouverture sans verrou confirmés. Target27G.
HEAD source593928a ajoute uniquement README (options Unreleased), aucun Rust
changé depuis ce vert. CI relancée automatiquement par cette doc nécessaire,
pas un rejeu de rouge ; aucune fusion sur l’ancienne tête. Régressions lib/
tagged_generations/tagged_floors/writer_keeps_its_lock en file posteCPU sous
timeout1200, sans ABSENT_OK,4jobs ; pas de résultat encore attribué.

Observation CI74 : dernier job core commencé14:23:51UTC toujoursen cours
après19:40UTC, étape core Ubuntu. APIjournal404 ; aucun cancel/rerun.
Ticket2026-12-02-la-ci-core-du-logo-ne-termine-pas.md ouvert ; ne pas appeler
cela attenteMac ni attribuer un test sans son journal. PR75 reste aussi
nonfusionnée/CI en cours. Les runnersMac de75 sont séparément en file.

ClôtureLockBusy : un chemin retiré dans git add a laissé d’abord le déplacement
seul dans e99f33a2a1 ; état et preuves ajoutés immédiatement98db2caa27 sans amend
ni force. Arbre final contrôlé par check_tickets :924en-têtesVERT, ticket clos
au bon emplacement et nouveau ticket de configuration ouvert.

## État de livraison de la reprise

Le lot docs est consolidé sur cx-lucivy-resume-docs-20261202-delivery pour
le pousseur (état et déplacement du ticket clos ensemble). La branche
intermédiaire cx-lucivy-resume-docs-20261202 reste préservée sur origin,
aucun amend/force/suppression. Nouvelle source PR75 à
593928a97c66de45436036741c676784daf6ef7c, Rust identique au vert88b6f40.

Validation complémentaire toujours en file : PIDposte3918934, session outil89956,
commande regression.sh épinglée sur593928a, sousposteCPU32G/4jobs/timeout1200.
Aucun calcul actif de cette commande au dernier relevé, pas de vert attribué.
Le script sauvegardera regression.log et regression.rc à sa sortie ; lire
avant toute suite, diagnostiquer un rouge avant rejeu. Ne pas doubler cette
entrée pendant qu’elle attend. CI75 en cours, PR brouillon, aucune fusion.
Aucun tag, publication, accès clé/service ou nettoyage réservé à Lucie.

Contrôle de livraison : la catégorie validation du ticket CI a été refusée
par la garde courante (familles moteur/produit) ; corrigée en moteur avant
dépôt. Les blancs du brut Cargo sont conservés octet pour octet et couverts
par SHA256SUMS ; contrôle de whitespace appliqué aux docs hors ces bruts.

Le pousseur classe docs uniquement les fichiers .md. Les preuves sont donc
présentées en relevés Markdown : corps bruts copiés automatiquement octet pour
octet, SHA original et longueur, sans réécriture des journaux. Originaux
préservés surluciepc au chemin des preuves et surtablette sous le mêmepréfixe
lucivy-paresseux/resume-20261202/preserved-raw. Aucun script exécutable ajouté
par ce lot documentaire ; les branches intermédiaires gardent aussi les
originaux Git. Les textes enveloppes ne sont pas un nouveau journal de test.


## Validation locale terminée

Régression terminée0 sur593928a97c66de45436036741c676784daf6ef7c :99lib+6
planchers+10générations+1verrou,0FAIL/0ignored. Témoin de course terminé dans
cette passe ; pas de diagnostic de la CI74 déduit. Avec3ciblés :119verts.
Preuves regression.log.md/.rc.md/.sh.md, originaux PC et cache tablette.
Plus aucune exécution/attente poste de ce lot aprèsretour de session89956.
PR75 prête à relire, fusion et CIcomplète encore attendues ; aucun version/tag.
La mention de file/PID ci-dessus est l’historique avant ce résultat.


## Mise à jour finale PR75

Voir [03-fin-ci-et-integration-pr75.md](03-fin-ci-et-integration-pr75.md) :
annulations sans runner diagnostiquées, relance des deux seuls jobs macOS,
22contrôlesSUCCESS puis fusion75ab32e6d61a6657e2110d44ac9f076f4787e9a1.
Ticket configuration clos ; aucune version publiée. Incident d’adresse auteur
du merge conservé dans son ticket ouvert et procédure gh corrigée pour la suite.
