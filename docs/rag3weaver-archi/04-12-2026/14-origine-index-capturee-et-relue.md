# Origine d'index capturée et relue après réouverture

## Tête et parent

Source qualifiée **081015af755722403c50ae5291f8ce839624f11e**, branche
`codex/archi-index-origin-runtime-04dec`, WT PC
`/home/lucied/git_workspaces/archi/04-12-2026-index-origin-runtime`.
Parent Recherche **cc36b06e8888d570834f7e8dbc46a8051d03d268**, projection
d433b7aa9c ancêtre vérifié ; ancien parent commun du témoin :12ed776a49.

Le témoin [c391](13-temoin-origine-index-persistee.md) est conservé octet pour
octet (blob vérifié). Ses preuves ROUGE0/1/0 restent intactes, pas rejouées
sur leur ancien pin. Rapport de contrat [12](12-contrat-identite-du-lancement-pour-la-carte.md).
Le réveil99aed n'est PAS sur ce parent ; ce lot ne le supprime pas d'une union
existante, n'en revendique pas les verts et ne compose pas implicitement ses
fichiers. Le nouveau champ Hosted est distinct de son reçu de fin.

## Raccord produit

- Module hôte neuf worktrees/index_origin.rs ; producteur Recherche
 target_identity/public_remote/résolution inchangés.
- Avant b.call(index), la source normale du backend donne une racine
 worktree canonique recoupée avec le manifeste. La projection canonique
 est appelée une fois ; ce sont des observations Git successives, pas une
 transaction Git ni une preuve de commit des octets indexés.
- Seulement après acceptation du journal : execution_id opaque dérivé de
 manifeste/journal ; origin {version,observed_at_ms,target,execution_id}.
 Capsule versionnée corrélée manifeste/backend/journal dans state_dir_of
 sous index-origin.json, écriture de fichier neuf/sync/rename/sync du dossier.
 Le marqueur premier-index reste son ancien chemin texte. Pas de migration
 implicite ni de nouveau registre global.
- Hosted garde la même capsule en mémoire pour l'exécution courante.
 Relecture disque après nouvel hôte : validation version, identités,
 journal/execution_id et racine. Aucune création d'état, ouverture de base ou
 commande Git par ce lecteur. Une absence/invalidation ne devient pas HEADB.
- Le suiveur transporte index_origin et execution_id sur progression/verdict.
 Carte et texte d'attache empruntent cette projection ; carte_si_avance ne
 recalcule plus son titre depuis Git.
- show_progress lit l'origine, y compris pour un index terminé visé
 explicitement ; sans capsule, index_origin=null et texte « identité de
 lancement non conservée ». Les étapes/progrès restent des données distinctes.
 L'absence de branche n'est plus présentée comme une HEAD détachée inventée.

L'échec d'écriture de capsule est journalisé, l'origine en mémoire devient
inconnue et la capsule précédente est retirée au mieux ; aucune ancienne
origine n'est volontairement présentée comme celle du nouveau lancement.
Ce traitement défensif n'est pas une qualification de panne disque/crash.
La capsule ne confère pas d'autorité ; ses références concernent la cible
déjà autorisée. Rien dans la carte ne devient une instruction issue du dépôt.

Coordination préalable envoyée : Recherche garde le producteur ; ED garde
UI/ACK/ancre et son témoin visuel. Le petit point carte_si_avance ne fait
qu'emprunter le champ convenu, pas de UI/bundle touché ici.

## Un exercice natif, vert

Publication et distant vérifiés avant passe. Même filtre exact que c391 :
`daemon_host::worktrees::tests::index_origin_tests::a_started_index_keeps_its_origin_after_branch_change_and_host_reopen`.
PosteCPU32G, j8, lib2589c50f6b, targetArchi unique,
timeout1200/confineur1100. **1/0/0,rc0,3,90s**, aucun ignoré.
`validation-k7o6lxqx` : **VERT0,restes[],nettoyé=true**.

Faits et assertions effectivement atteints :

1.15petits.rs jetables, index réel retenu par embedder local sous origin-a ;
 HEADobservéA `b09d32dd9864cd8df88b36389c0b129567a207c6`.
2.Attache acceptée avec index_origin structuré, execution_id non vide,
 racine exacte, brancheA et HEADobservéA.
3.Checkout origin-b et commitvideB, mêmes octets sources ; show_progress
 pendant ce même index rend une origine strictement égale à la captureA.
4.Vraie fin de l'index, fermeture backend réussie, destruction de l'hôte et
 de ses handles ; nouvel hôte sur mêmes données, backend réellement rouvert.
5.show_progress rend encore l'origine entière strictement égale àA : même
 execution_id, timestamp, target/root/id/branche/HEAD.

Origine des trois reçus :

- execution_id `index-433c3f7594617f6dbb4b0f89ad8194b950fd3e5ac0b308905163996a455efdbf` ;
- observed_at_ms1796414499561 ;
- target.context.target.id61ed5595b6c2 ;
- root `/tmp/.tmpEXHBJF/rag3db-essai` ; labelcode-rag3db-essai ;
- git.branchorigin-a/git.commitA/remote=null.

Tous les invariants de ce témoin sont atteints et verts. Pas de nouveau
rouge, pas d'exercice répété, aucun appel modèle (factory refuse tout appel).
Ce natif n'est pas une preuve d'affichage DOM ; ED garde ce parcours.

## Preuves conservées sur luciepc

`/home/lucied/.cache/rag3weaver-build/archi-index-origin-runtime-20261204/` :

- run-0810.sh, pilote exact/HEAD et propreté vérifiés ;
- run-0810.log SHA256
 `cc27c9a0f08d72a40c787b99d3ea16f07ef304f62f1fb8b711f127e4d05e3f7b` ;
- evidence-0810.json SHA256
 `939ecc6d689f90bd5989f58290721aaef35908bf86d38255b808c60645af933f` ;
- source-0810.json et reçus privés du confineur ;
- manifeste8pièces manifest-0810.json SHA256
 `5db9d92bf77e8d9ee13e86f1c579bf90e3b192d91d35b7bfaf31761c67b022da`.

Aucun job du lot encore actif. Anciennes preuves c391 et branches conservées.

## Limites et suite

Qualification de la voie hôte normale examinée, pas de toutes les sources
de vues/CALL_VIEW, autres portes index, I/O fautif, crash ou reprise d'index
interrompu. La capsule encode une observation de lancement ; elle n'annonce
jamais un commit réellement figé des octets ingérés. L'écriture synchrone
n'est pas à elle seule une preuve de récupération après panne.

Le chemin ancien reçu/absence est implémenté et rendu explicite, mais le
témoin inchangé c391 ne l'exerce pas comme cas indépendant : il qualifie la
nouvelle capture et sa relecture. Source nonGit/HEADdétachée/absence de remote
restent les valeurs du producteur ; leurs anciens verts ne sont pas prêtés
à ce lot. Pas de F9/lib entière ni de nouvelle passe UI.

Ticket ouvert. Parent disponible pour composition ED explicite et gelée ;
aucune union99aed/UI, intégration master, opération de file ou déploiement.
