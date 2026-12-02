# Reprise arbre principal : console embarquée qualifiée, 2 décembre 2026

Lecture de la passation03 sur origin/master et du rapport01, section Reprendre,
puis queue/log/landed de luciepc : le rapport initial est bien atterri en PR1149,
aucun ancien lot arbre à redéposer. Le lot3d reste dépendant d'embarquement :
les champs expires_at/modèles/limites du Directory ne sont pas encore livrés.
Le travail indépendant suivant, lot0b, est désormais terminé dans nect4r.

## Livré

[PR nect4r36](https://github.com/L-Defraiteur/nect4r/pull/36), fusionnée après
deux jobs CI verts. Tête88713e638255dee1fd986388a4e7713c555d063d, fusion
main **e6516eeee6fd4590091c07a8c7686ed08aa645aa**, ascendance contrôlée après fetch.

Feature console optionnelle, rust-embed/debug-embed et MIME : la console
construite est embarquée dans le binaire, ses pages profondes reçoivent la SPA,
les ressources absentes restent404. Sans feature :404console_not_built traduit.
Routes API/session et authentification conservées. README et CI autonome
décrivent/jugent les deux configurations. Aucun Directory/clé/modèle/UI
produit modifié, aucun serveur installé ni fournisseur réel contacté.

## Rouges et qualification

Rouge sur SHA poussé5cd193a35d3fceaf23c01c6a229535a7a53769e3 : sans feature
1FAIL/1PASS (not_found au lieu de console_not_built), feature vide2FAIL/1PASS
(index404 et script absent), rc101. Puis correctif, qualification source
**39690efdeb425a4dcfdf11fc1834022269641cc5** :

- Rust sans feature :85PASS/0FAIL/0ignored ; avec console :86PASS/0FAIL/0ignored.
- Frontend :102PASS, build et check-dist verts.
- Vrai ELF du compiler-artifact embedded_console, SHA
  7e6a587ca03f978307cd038c09b5d3165ceca971815d789507f25194235d434f :
  trois témoins HTTP existants repassent avec console/dist déplacé HORS
  worktree, rc0 ; dist restauré après le juge, SHA ELF inchangé.
- CI source qualifiée verte, puis CI du dernier commit documentaire88713e6
  verte avant fusion (run46967749528, deux jobs1m59).

Un rouge CI a été diagnostiqué, pas rejoué aveuglément : le juge de reprise
de recharge armait failNext avant chargement des comptes. Une lecture pouvait
consommer l'injection destinée au paiement. Lectures lentes20ms rendent la
course rouge sur99f20d1 (1FAIL ciblé, dix non sélectionnés). Le fix conserve
les lectures lentes mais perd seulement UNE réponse du premier POST/credits,
après exécution : toujours deux POST/même clé et une recharge effective.
Aucun timeout élargi, aucune logique UI/FakeApi partagé modifiée. Les hausses
incidentes de huit dépendances ont été retirées ; treize packages sont ajoutés
pour l'embarquement, sans changer une version déjà épinglée.

Les tickets nect4r sont corrigés sous docs/tickets/closed/ :
2026-12-02-embed-console-in-server.md et
2026-12-02-credit-retry-witness-targets-unrelated-read.md.
Rapport détaillé nect4r : docs/02-12-2026-console-embedded.md.

## Preuves et ressources

16fichiers532717octets sur luciepc, sous
~/.cache/rag3weaver-build/arbre-console-embedded-02dec-proofs-r1 ; copie locale
arbre-console-embedded-02dec-proofs-pc-local-r1 dans la même racine.
Réempreinte locale complète taille/SHA, zéro écart/extra. Manifeste17e fichier
**e7f3f68627f4aa6621e76bdb2ee540b6e0aa3064aad0c303c5d50543d3d4262b**.
Bruts rouges et premier échec CI conservés, pas remplacés par les verts.

Sous poste cpu/timeout20m/jobs8, target dédié de la session sur luciepc :
~/.cache/rag3weaver-build/target-arbre/02-12-2026-nect4r-lot0,
25249780515octets apparents au relevé, sous32Gio. Aucun nettoyage de target,
worktree, preuve, branche distante ou ressource d'autrui. Aucun test restant
actif dans ce lot après qualification ; aucun service persistant lancé.

## Reprendre

Worktree nect4r luciepc : ~/git_workspaces/arbre/02-12-2026-console-embedded,
branche arbre/2026-12-02-console-embedded, propre, tête88713e6 poussée et
ancêtre de main après fusion. Clone précédent lot0/lot3c préservé.
Ne pas rejouer0b sans nouvelle cause ; aucun besoin de pose du serveur ici.

Prochain travail du rapport initial :3d, SEULEMENT après le pin Directory
d'embarquement et relecture du contrat API actuel. Embarquement est prévenu ;
pas d'extension de trait concurrente, aucune opération réservée à Lucie anticipée.
Les vieilles fenêtres/GO de novembre restent historiques et non réactivés.
