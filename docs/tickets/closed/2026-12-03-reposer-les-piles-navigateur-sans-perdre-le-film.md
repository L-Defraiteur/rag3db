# Reposer les piles navigateur sans perdre le film

- **État** : corrigé, PR1197 intégrée à1df8f6deb482786c7aa6c368a12a52f4279acf46 ; clôture du3décembre2026
- **Famille** : produit
- **Gravité** : blocage du lot browser-stacks-no-freeze ; témoin pouvant suspendre sa suite
- **Atteignable en service** : non pour le gel de la fixture ; lecture des piles réelle conservée dans le harnais
- **Touche rag3weaver** : oui, src/daemon_host/navigateur.rs et ses témoins
- **Pour** : codeparsers
- **Signalé par** : Lucie, refus du pousseur du2décembre23:47:06

## Rouge et sources conservées

Ancienne branche codeparsers/browser-stacks-no-freeze figée à
22b7105cf8a143b041c52373da7b37f19cd04e7d.
Témoin rouge historique :0bbad2ee99e75c3a634d54861f7a79327262a478,
arrêt du propre processus1006ms avant correctif ; sous charge20.5s observées,
attente voisine15s. Pas de changement du seuil300ms pour obtenir un vert.
Attestation historique PC : ~/.cache/rag3weaver-build/attestations-codeparsers/browser-stacks-no-freeze.log.

Refus de repose : sur d076b4f28040cb43281b79e712d0a7f8e148ba4a,
conflit de contenu dans extension/rag3weaver/src/daemon_host/navigateur.rs,
consigné dans pusher/log.tsv à23:47:06. Ce rouge de Git n'est pas un rouge
fonctionnel supplémentaire ni une preuve que les anciens témoins sont rejoués.

## Cause et résolution attendue

master a intégré le film (758fee7f62), puis renommé ses méthodes en anglais
(5985fe9e57). Les champs film et stacks_reader, puis leurs initialisations,
sont ajoutés après stacks_reported dans les deux branches : conflit structurel.
Garder les deux capacités, les événements Page.screencastFrame et leur ACK,
start_filming/end_the_film et l'assemblage au Drop de master.

Reprendre le lecteur injectable et la remise à zéro du calme APRÈS une lecture
qui a pris du temps. Par défaut, lecture des vraies piles de l'hôte ; dans le
témoin seulement, lecture d'un enfant traçable pour ne pas suspendre la suite.
Le point3 du ticket ED
`docs/everything-declarative/tickets/2026-12-02-la-relecture-d-une-tache-ne-repond-pas-sous-la-charge-d-un-train.md`
reste sa source de besoin ; sa relecture bloquée n'est pas déclarée corrigée ici.

## Qualification et fin

Branche neuve cx-codeparsers-browser-stacks-no-freeze-02dec-r2 depuis master,
worktree tablette02-12-2026-piles-sans-gel-r2 ; ancienne branche préservée,
pas de force push. Conserver le conflit et sa résolution avant tests.
Bâtis/tests à luciepc sous poste32G et timeout,8jobs ; réattribuer le target CP
avec sa garde officielle après vérification d'inactivité, sans toucher aux
sources/preuves des autres lots. Aucun target du pousseur emprunté.

Témoins ciblés : a_request_in_flight_past_its_bound_leaves_the_host_stacks_in_the_journal
et a_filmed_page_gives_its_film_at_its_real_pace, navigateur EXIGÉ, sous confineur,
bus privé et budget ; absence de navigateur n'est pas un vert. Puis attestation
check_features sur tête exacte. Le pousseur fait la passe complète selon procédure.

Fermer après qualification, redépôt puis intégration réellement confirmée.
Un rouge inattendu est diagnostiqué avant nouvelle action. witness-hosts-close-2
reste en file, les poignées attendent : cette résolution n'est pas leur déblocage.


## Résolution préparée après conservation du conflit

Application3voies du diff23f308b56f..22b7105cf8 reproduit exactement deux zones :
champs film/stacks_reader, initialisation film:None/stacks_reader:Box::new.
Stages Git1=a5f568121d366297c8a610715594c64e0b30e45c,
2=3282952591676f726a3e54185a743be697299429,
3=b589c21e3aeaecb5cde7d580c4a99c9a385f371f conservés avec le fichier en conflit.
Résolution additive des deux zones, aucun choix global ours/theirs.
Le reste du patch original se compose sans conflit avec les événements et Drop
du film de master. Le témoin film existant est conservé intégralement.
Archives tablette : ~/.cache/codeparsers-notes/browser-stacks-repose-20261203/,
patch, versions base/master/lot, conflit, stages et commit du rouge historique.
PC : même préfixe/original-refusal (journal du refus et attestations anciennes).
Ces attestations ne seront pas fournies pour la nouvelle tête.

## Deux exacts verts sur la résolution6afd

Sur6afd71f3dd7ddf1cb394bb3a7d95c78cdbd79465, arbre propre et navigateur exigé :
2PASS/0FAIL/0ignored,4.92s. Relevé réel de l'enfant :1lecture,72ms ; pause maximale
du processus20ms (<300ms inchangé). Le témoin du film, inchangé depuis master,
vérifie sa durée réelle, ses images et la conservation des fichiers étrangers.
Un film du témoin de piles est conservé dans le dossier dédié de cette passe.

Confineur validation-e2hdubny : VERT,code0,erreur:null,restes:[],nettoye:true.
Poste CPU32G,8jobs, budget global1800s après acquisition et enveloppe35min.
Features explicites : rag3db-native,burn-embedder,burn-ocr,code,daemon,postgres,
openai-llm,anthropic-llm,token-count,navigateur. Aucun saut silencieux accepté.

PC : ~/.cache/codeparsers-notes/browser-stacks-repose-20261203/targeted-6afd/ :
head.txt,source.sha256,test.log,test.rc,validation/,films/.
Les14payloads de source/conflit sont vérifiés sur les deux hôtes par
source-manifest.json. Le rouge historique n'est pas rejoué ni remplacé.

La tête suivant ce constat ne change que ce ticket : mêmes octets Rust testés.
Étape restante avant dépôt : check_features sur cette tête documentaire exacte,
arbre propre, journal dans le même préfixe/final-features/. Lire le résultat
conservé avant toute reprise ; ne pas relancer une qualification déjà finie.
Une réussite de ces deux tests ne clôt ni le défaut FD partagé ni la relecture ED.


## Clôture vérifiée le3décembre2026

Le redépôt du03/12 à00:18:41 a été accepté avec rang2 restauré automatiquement,
branche cx-codeparsers-browser-stacks-no-freeze-02dec-r2,
tête41dc8f260e356c6532b15af7d69f142b219f34de. Son check_features exact est
VERT9/9, code0, arbre propre ; journaux et head.txt dans
~/.cache/codeparsers-notes/browser-stacks-repose-20261203/final-features/ à luciepc.
Les deux témoins exacts et le confinement verts sont détaillés ci-dessus ;
le rouge historique et les preuves du conflit restent conservés.

La ligne landed.tsv relue à luciepc associe browser-stacks-no-freeze,
la tête41dc8f260e356c6532b15af7d69f142b219f34de et le master qualifié
eb4f64f243e26ea586ee9addf61daf41aa92cde1. Attention : cette dernière valeur
est la tête finale du train, pas le commit de fusion de la PR.
La PR1197 est MERGED, commit1df8f6deb482786c7aa6c368a12a52f4279acf46 :
https://github.com/L-Defraiteur/rag3db/pull/1197.
Les deux commits sont ancêtres de origin/master (contrôle merge-base).
Le code de master contient stacks_reader, son défaut host_stacks, le témoin
sur enfant traçable, read_stacks_past_the_bound et les méthodes du film.

ED prévenu dans son fil : le relevé de piles est disponible sur ce master
pour la prochaine occurrence de relecture bloquée. Cela ne déclare pas cette
relecture corrigée. Seul ce ticket de reprise est fermé ; le ticket ED de
relecture, le défaut FD partagé et witness-hosts-close-2 restent distincts.
Aucun déblocage des poignées n'est déduit de cet atterrissage.
