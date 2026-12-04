# Fin du premier index : destinataire, avis et clôture

## Source et contrat

Source qualifiée `99aed72be969a57b5b531111c3da63b4075a05e4`, branche
`codex/archi-first-index-wake-witness-04dec`, base coordonnée800c948947.
Worktree PC `/home/lucied/git_workspaces/archi/04-12-2026-first-index-wake`.
Ticket [attente d'index](../tickets/2026-11-16-l-attente-d-index-d-un-pas.md),
contrat C7/Lucie018aeb0eb1.
Le [rapport10](10-premier-index-reveil-temoin.md) garde les premiers rouges
91ba(E0283),3297 et le comparatif15/15 :23a4 normal/6332 muet sans livraison.
Aucun de ces journaux n'est remplacé par un vert.

À l'attache demandée par une tâche, le service de worktrees dispose du backend
appelant posé par l'hôte. Le raccord capture sa tâche dans le registre, son
ouverture_ms, le run de chat actif et le curseur de boîte. Rien de cela n'est
accepté depuis les arguments du modèle ou les fichiers du dépôt.

Un reçu de fin accompagne l'exécution du suiveur : verrou unique pour l'état
fin/non-fin, abonnements et déduplication tâche/ouverture/run. Un abonnement
arrivé après la fin reçoit le résultat conservé ; cela couvre la fenêtre où
l'ouverture du backend indexé a déjà démarré son premier index. Une ouverture
spontanée sans demande n'abonne aucune tâche. Le flux repos/RepoIndexed et les
compteurs existants restent publiés comme avant.

Le reçu livre par `post_to_teammate` sous `from=background,kind=message` : même
boîte et même lancement/sérialisation que les fins de commandes, sans autre
boucle d'agent. L'append conditionnel vérifie les stops depuis la capture sous
le verrou d'écriture de la boîte ; un stop observé avant cet append le refuse.
La tâche doit toujours exister avec la même identité d'ouverture.
Le texte de conduite est fixé dans le runtime ; le verdict est cité en JSON
comme données, avec run demandeur/backend de tâche dans les métadonnées.
Une erreur ou un reste du verdict ne sont pas transformés en succès par ce
texte. La réaction d'un modèle réel n'est pas exercée ici.

Coordination Recherche : aucun changement de résolution racine/nom/manifeste.
Dans attach_with, seule capture avant ouverture et passage au lanceur ;
Recherche garde le lot homonymes. Hosted ajoute un reçu sous cfg(code).
Le champ index_progress et sa projection demeurent inchangés.

## Qualification native hermétique

Publication avant exécution. Même lib2589c50f6b, target Archi unique, poste
CPU32G, j8, timeout1200/confineur1100. Chaque cas est une commande exacte,
séquence fail-fast ; aucun cas ignoré. Pas de modèle fournisseur : Callback
local et vrai index miniature de15sources, embedder local retenu à une barrière.

| Cas | Juges | Durée | Résultat effectif |
|---|---:|---:|---|
| Premier tour avec réponse |1/0/0|2,95s|1message de verdict,2frontières,2ended,avis texte unique|
| Premier tour muet |1/0/0|2,85s|fin muette réelle puis1message,2frontières,2ended,avis texte unique|
| Stop explicite avant fin |1/0/0|3,56s|index terminé côté IDE,0message de verdict,1frontière/ended,0réveil|
| Tour actif retenu |1/0/0|3,17s|verdict en boîte pendant Callback retenu,0second Callback concurrent,traitement séquentiel puis1ended|

Dans chaque cas, les deux abonnés IDE reçoivent le même achèvement
RepoIndexed(ok=true,15fichiers/15symboles). L'autre tâche réellement ouverte
conserve exactement sa boîte initiale. Deux abonnements supplémentaires de la
même capture puis deux finish supplémentaires du même reçu ne produisent
aucun message/avis additionnel : doublon injecté à la primitive de reçu, pas
deux index artificiellement présentés comme une seule exécution.
Le pic de Callbackconcurrents est1.

L'avis de résultat est un vrai report teammate/host_copy en boîte, pas done :
« Le premier index est terminé. Je te préviens de son résultat ; ce tour est
terminé. » Le cas actif consomme la nouvelle frontière dans le même tour
(un seul ended) ; il n'ouvre pas un agent en parallèle. Pas de DOM navigateur
revendiqué par ce témoin natif.

`validation-a0m4sw28` : **VERT0,restes[],nettoyé=true**.

Deux régressions existantes, même SHA :

-`the_end_of_the_first_index_of_an_attached_worktree_is_published` :1/0/0,6,32s ;
  compteurs et publication initiale, réattache sans doublon.
-`a_background_command_that_ends_is_told_at_the_next_step` :1/0/0,4,22s ;
  vraie commande locale de fond, réveil conservé.

`validation-5x_glozp` : **VERT0,restes[],nettoyé=true**.
Total6juges distincts/6invocations vertes. Aucune commande du lot encore active.

## Preuves et reprise

Tout reste sur luciepc :
`/home/lucied/.cache/rag3weaver-build/archi-first-index-wake-20261204/`.
Scripts `run-99aed.sh` et `regressions-99aed.sh`, leurs journaux,4journaux ciblés,
4evidence JSON,2journaux de régression et tous les rouges précédents.
Manifeste local50pièces `manifest-99aed.json`, SHA256
`cf6a78c0c9426cc8076c9f3314d1ccdc6fb2c13da089649411257fd8bb568484`.
Les reçus complets du confineur (autorités privées incluses) restent locaux,
pas publiés dans Git.

Empreintes des4evidence :

-visible `324c48d766cc2df9c2609d38d16779e89e0b1d38467c87ab073ccbff04b0059a`
-muted `8b9d3fccd559c9c7e3f746f5946010d42067a5a0f0a9d8b346c0bd2ff393b84f`
-stopped `0a5d23d78f9e952d566fe3de5a2b0ca617b0ffbb4df1bf350311f139e1d6840a`
-active `dcbd6fede6117316069c444823cbb92633ab405fadc84abe8f114bb446da5429`

## Limites

Qualification ciblée de cette voie d'attache et de son suiveur ; pas de preuve
universelle pour chaque entrée index hors de cette voie. Pas de F9/lib entière,
de parcours navigateur, ni de modèle réel. Pas de redémarrage de l'hôte pendant
l'index : le reçu est en mémoire, ce lot ne promet pas une file durable.
Réouverture pendant index, défaillance de stockage de boîte et verdicts
échec/partiel restent à éprouver spécifiquement ; ne pas déduire leur
qualification des succès ci-dessus. La suppression sur stop et la déduplication
ne sont pas un mécanisme d'annulation physique de l'index, qui finit dans le
témoin stop et publie normalement sur le flux IDE.

Ticket ouvert, aucun dépôt dans la file, aucune intégration/déploiement.
La source est disponible pour revue/composition coordonnée avec Recherche.
