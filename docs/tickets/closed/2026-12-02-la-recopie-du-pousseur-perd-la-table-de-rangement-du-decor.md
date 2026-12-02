# La recopie du pousseur perd la table de rangement du décor

- **État** : corrigé 42111bc1841ef957816c3b2a80d9633fc93816a7 (PR1176 fusionnée, recopie et reprise vérifiées le2décembre)
- **Famille** : produit
- **Gravité** : blocage, pousseur en pause après PR1175
- **Atteignable en service** : oui, qualification de la copie cache après atterrissage d'un lot
- **Touche rag3weaver** : oui, outils de livraison tools/poste
- **Pour** : codeparsers, coordination orchestration
- **Signalé par** : Lucie, refus de recopie du2décembre21h54, last-recopy.log

## Preuves avant correction

PR1175 atterrie :93c2de439c2ca57b664385e6535957d5763bbb3d.
Pousseur actif revenu à SHA256
6cab0167be738c85f061dc42c00390cccb8b164c1faf6511a7f762e5ec4b7717.
Source atterrie :c6f14746f8e1f96a81249326e9d7c11f66b1b4bade28fee892a98e9d5420efe6.
Table dans le WT réel ET dans son origin/master :
29702525f027102ea0efae818ab02668b905b1735ec387b20cb5af372835fbad.
Pas de rangement.txt à côté de la copie cache.

Last-recopy.log conservé sur luciepc dans ~/.cache/rag3weaver-build/pusher/ :
SHA2561bfd34046b48348bd8224fd825d4c02f465f3d4c499a5db54ea8b8ebf9839325.
Pause SHA256f4c409470cbf37a1b71d38868483ad7192cba965a2d4bf003208324c7a4e13eb.
Cas74 : RANGER ici:~/git_workspaces/author-p/wt-propre refusé hors racines,
liste des racines vide ; tl-a/tl-b non déposés, échecs de rangement en cascade.
Aucun de ces échecs ne prouve un défaut de chemin ou un worktree réellement sale.

## Cause

Le décor Git miniature de test_pusher.sh ne commite pas rangement.txt. Le script
source prend alors une table ambiante, à côté de BASH_SOURCE[0]. Le même script
copié dans le cache ne la trouve plus. En production, git show de la table depuis
le WT réel fonctionne : ne pas confondre absence du sidecar et absence de la
ressource autoritaire. Ni élargir les racines ni poser un fichier à la main dans
le cache actif ne corrige le contrat de qualification.

## Travail attendu

Fournir au décor la vraie table dans son Git comme en production ; rendre la
lecture Git autoritaire et son absence bloquante, sans repli ambiant silencieux.
Témoin ciblé non destructif sur source/copie isolées, avec et sans table Git,
puis qualification complète du témoin contre la copie isolée, sous poste et
budget. Vérifier les SHA du chemin réellement déployé, garder les preuves.

## Clôture et limites

Correctif poussé, tests ciblés et témoin intégral qualifiés sur tête exacte,
rapport transmis à orchestration. La recopie opérationnelle et la reprise de
file restent séparées : aucune pause levée, aucun step/run, aucun retrait de
ressources de production pendant ce chantier. Les décors de tests sont isolés.
Ce ticket ne vaut pas audit des autres capacités destructives du rangement.

## Rouge ciblé avant correction

Sur8aba6a48df93e0ff5fe1fe8f3029ad39b2ebd87f, six tests via l'entrée enqueue
réelle uniquement :4PASS,2FAIL précis,0ERROR/skip,rc1. Sans table dans Git,
source ET copie cache munies d'une table adjacente déposent à tort le rangement.
Les deux tests avec table Git passent déjà ; une fausse table adjacente ne prime
pas Git. Aucun step/run/tidy appelé, décors conservés. Preuve tablette :
~/.cache/codeparsers-notes/pusher-recopy-1175-20261202/targeted-red-8aba/.

## Correction qualifiée, reprise opérationnelle encore distincte

Correction c54666c877d589522245d1c57bf0486820527a01 poussée avant exécution.
Six ciblés VERTS (source/copie, table Git présente/absente, faux sidecar, dépôt
sans rangement). Test intégral contre COPIE ISOLÉE, sans rangement.txt adjacent :
175VERT/0ROUGE,rc0,521.1950992299244s attente poste comprise, sous poste cpu,
32G et timeout600. Le cas74 passe, sans modification de ses assertions.
Archive PC : ~/.cache/codeparsers-notes/pusher-recopy-1175-20261202/qualification-c546/.
SHA du script qualifié :
e3e0c3aa70d54ab682e37e3e9a520d126499ae857e93e3f123f5dd8cce2c5b26.
Les derniers commits documentaires ne changent pas ces octets qualifiés.

La table vient de Git seul, son absence bloque RANGER explicitement ; sans
rangement demandé, le dépôt reste possible. Fetch/politique absente retiennent
le rangement planifié. Le décor commite la vraie table comme la production.
Les racines et le délai ne sont pas élargis. Pas de table posée dans le cache actif.

L'unité réelle rag3weaver-pusher.service exécute /bin/bash puis le cache pusher.sh
run, PID2234721 ; le descripteur255, lu par pread sans changer sa position,
et le fichier restauré ont tous deux l'empreinte6cab0167… ci-dessus. Pause et
last-recopy.log restent aux empreintes initiales. Aucun tidy.tsv/tidy-decl de
production au relevé. Ces données sont archivées dans deployment-check.json et
process-script-check.json à côté de initial/ (copie fidèle des preuves initiales).

Orchestration informée de la cause, des preuves et du correctif. Ticket maintenu
ouvert tant que la réparation n'est pas atterrie/déployée et la récupération de
la file vérifiée par son porteur. Aucun step/run de production, retrait réel,
recopie active, changement d'ordre de file ou levée de pause par cette session.
Les step/rangements de la qualification concernent seulement ses décors jetables.


## Clôture vérifiée — 2 décembre, après reprise par orchestration

Cette section remplace les états opérationnels d'attente ci-dessus, conservés
comme historique. PR1176 **MERGED**, mergeCommit
42111bc1841ef957816c3b2a80d9633fc93816a7, mergedAt2026-12-02T21:27:57Z ;
ascendance de ce commit dans origin/master vérifiée après fetch (master relevé
6f6bb0c93ff1f960b5427b43c69680dc99d02bbc).

Le journal du pousseur atteste : témoin source vert22:27:25, témoin ciblé
vert22:27:26, lot poussé22:28:01, **recopie pusher.sh verte22:36:55**, puis
recopie chez lucie-tablette au même instant. Le journal de recopie intégral
compte175verts,0rouge. Son SHA256 après cette reprise est
c14ff06c947cc55b66297e076edb6c69b7bc9ffebdadd30f4432a4a1d9fe8879.

Trois mesures concordantes sur le SHA256 complet qualifié :
**e3e0c3aa70d54ab682e37e3e9a520d126499ae857e93e3f123f5dd8cce2c5b26** :
cache PC, script ouvert FD255 du PID2234721 (pread sans déplacer sa position),
et cache tablette. Le FD désigne désormais le chemin pusher.sh actif.
Pause absente au contrôle2026-12-02T21:39:43Z. Des lots suivants ont été poussés,
dont search-in-files-verdict-02dec et arbre-console-qualified-02dec à22:37,
puis ed-preferences-recipe-02dec et nect4r-2-integration-status-02-12 à22:38.
La reprise opérationnelle a été pilotée par orchestration, pas par ce lot de clôture.

Preuves PC conservées dans
~/.cache/codeparsers-notes/pusher-recopy-1175-20261202/closure-pr1176/ :
pr.json (sortie gh), events.tsv, last-recopy.log et runtime.json. Les preuves
initiales et la qualification isolée restent dans leurs dossiers précédents.

**Ce seul ticket est clos.** witness-hosts-close-2 est encore en file au relevé ;
aucun déblocage de tool-output-handles-2 ou du lot2 output: n'est déduit de cette
réparation. Le ticket search_in_files et les autres tickets restent ouverts.
