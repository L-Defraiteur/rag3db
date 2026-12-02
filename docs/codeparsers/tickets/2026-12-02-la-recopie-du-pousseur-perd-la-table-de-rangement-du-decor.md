# La recopie du pousseur perd la table de rangement du décor

- **État** : en cours, diagnostic établi, pause conservée et aucun retrait opérationnel autorisé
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
