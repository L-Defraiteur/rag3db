# Un arrêt laisse le catalogue ouvert, et l'ouverture suivante rejoue seize minutes sans rien dire

- **État** : ouvert (21 novembre 2026, écrit par G à la demande de c7)
- **Pour** : everything declarative (l'arrêt et la réaction de la montre), cœur (le rejeu et le point de reprise)
- **Famille** : moteur (le rejeu du WAL), et produit (l'arrêt de l'hôte)
- **Gravité** : haute. Pendant seize minutes, la recherche du dépôt de la tablette a été indisponible pour toutes les
  sessions, et l'ouverture ne disait pas si elle avançait.
- **Atteignable en service** : oui, à tout arrêt de l'hôte pendant une réindexation de la montre
- **Touche rag3weaver** : oui (l'arrêt au Drop d'un backend, la réaction `reindex_on_change`, l'ouverture)

## Ce que c'est

Le 21 novembre 2026 à 01 h 55, la pose d'un hôte neuf à la tablette arrête l'ancien. Son journal
(`~/.local/state/rag3weaver/daemon.log`) dit, pour code-rag3db-depot :

```
01:55:18.187 [réaction] réaction figée (catalogue) : réacteur figé : pas arrêté en 30 s (4 exécution(s) faites) — sa tâche est lâchée sans être attendue
01:55:18.187 [backend] arrêt au Drop : 1 réacteur(s) figé(s) — catalogue laissé ouvert, rejoué à la prochaine ouverture : …
01:55:18.611 [démon] fermeture : …/code-rag3db/templates/backends/code/rag3db.json : 1 réacteur(s) figé(s) — catalogue laissé ouvert, …
```

Ce réacteur est la réaction de la montre (`reindex_on_change`) : à l'arrêt, elle en était à sa 4ᵉ exécution, une
réindexation qui écrivait dans le catalogue. Il reste à côté de la base un `.wal` de 15,7 Mo, daté de 01:54:55.

Le nouvel hôte ouvre le dépôt à 01:55. Jusqu'à **02:11:27**, `/call` répond 422 : « …/rag3db.json s'ouvre depuis N s
(son schéma et ses index se chargent) : cet appel n'a rien fait, recommencez dans un moment ». Pendant ces seize
minutes :
- un seul fil (`demon-3`) calcule à ~95 % d'un cœur et lit très peu (rchar d'environ 1 Mo en 5 s) ;
- la base et le `.wal` ne changent ni de taille ni de mtime, et l'hôte n'écrit presque rien (wchar +265 Ko en 60 s) ;
- le journal de l'hôte ne dit rien de l'ouverture ;
- la pile ne se lit pas (ptrace refusé aux utilisateurs).

À 02:11:27, la base et le `.wal` sont réécrits d'un coup (wchar +200 Mo), puis la recherche répond. C'était le rejeu du
WAL, puis le point de reprise et la mise à jour de l'index vectoriel (lecture d'ED). La lib était 4ad394f4d2, sans le
moteur HNSW neuf de hotfixs.

## Trois défauts

1. **L'arrêt laisse le catalogue ouvert, sans point de reprise**, parce qu'une réaction de la montre ne s'arrête pas en
   30 s (ED). Un arrêt devrait interrompre la réaction entre deux fichiers, ou attendre sa fin bornée, et faire son
   point de reprise.
2. **Rejouer 15,7 Mo de WAL prend ~16 min de CPU** avant de rendre la base (cœur et hotfixs). À reproduire hors
   service : avec la lib 4753938c9d (le HNSW neuf), et avec 4ad394f4d2.
3. **L'ouverture ne dit ni son étape ni sa progression.** « s'ouvre depuis N s » ne distingue pas un rejeu qui avance
   d'une boucle. Il faudrait l'étape (rejeu du WAL, point de reprise, index) et une mesure de progression, au journal
   et dans la réponse 422.

## D'ici les correctifs

G pose un hôte neuf seulement quand la montre est au repos (`watches.code` sans réaction en cours), pour ne pas couper
une réindexation.

## La preuve de la fermeture demandée (21 novembre 2026, 06 h 17 et 07 h 08)

- **06 h 17, arrêt brutal** (pose de l'hôte du matin à la tablette) : la montre, au repos depuis 06 h 04, s'était
  réveillée à 06 h 17 min 19 s. À l'arrêt, à 06 h 17 min 43 s, le réacteur s'est de nouveau figé (« pas arrêté en
  30 s (32 exécution(s) faites) — catalogue laissé ouvert »). Le rejeu à l'ouverture n'a duré qu'environ une minute :
  la réaction coupée avait peu écrit.
- **07 h 08, fermeture demandée avant l'arrêt** (pose du second hôte à la tablette) : le dépôt et la tâche atelier ont
  été fermés par `POST /backend/close` avant l'arrêt de l'hôte, la montre ayant été active à 07 h 01 min 58 s. Le
  dépôt s'est fermé en environ 10 s, la tâche en moins d'1 s. **Le point de reprise a été fait** : aucun `.wal` à côté
  de la base après la fermeture, et aucun « réacteur figé » ni « catalogue laissé ouvert » au journal, ni à la
  fermeture ni à l'arrêt qui a suivi. L'hôte neuf a rouvert le dépôt sans rejeu.

**D'ici le correctif**, toute pose d'un hôte ferme d'abord ses backends de code par `/backend/close`, puis arrête
l'hôte. C'est la règle tenue par G depuis le 21 novembre au matin.

## Un quatrième défaut : la fermeture d'une pose survit au redémarrage (07 h 08 - 07 h 2x)

Les deux fermetures de la pose de 07 h 08 (`/backend/close`, raison « pose du second hôte (G, 21 nov.) ») ont été
**relues par l'hôte neuf** : à 07 h 24, `daemon_status` montrait encore 12389e156742 (le dépôt de Lucie) et
2fb80390ed75 (la tâche atelier) en `held_closed`. Les recherches et écritures de Lucie, qui commençait son essai,
étaient rangées ou refusées jusqu'à ce que G les relève par `POST /backend/open`. Une fermeture dont l'auteur a disparu
(sa session fermée, l'hôte redémarré) ne devrait pas tenir au-delà de son délai sans le dire ; et un script de pose
doit relever ses propres fermetures après le réveil (fait dans celui de G).

## Le coût de l'ouverture elle-même : 35 s sans WAL à rejouer (21 novembre 2026, 11 h 49)

Pour une copie demandée par ED, le dépôt de la tablette a été fermé proprement par `POST /backend/close`, à 11 h 49 min
42 s : point de reprise fait, aucun `.wal` à côté de la base (4,55 Go), aucun réacteur figé. La fermeture a pris 7 s
(« backend fermé : VmRSS 1653 → 458 Mio »). La copie par reflink a pris moins d'1 s, et `POST /backend/open` a levé la
fermeture à 11 h 49 min 51 s. **Le dépôt n'a répondu qu'à 11 h 50 min 26 s : 35 s de réouverture, sans aucun WAL à
rejouer.** Le journal de l'hôte ne dit rien entre la levée et la fin (défaut 3 ci-dessus). C'est donc le coût
d'ouverture lui-même (catalogue, index vectoriels, plein texte ?) qu'il faut comprendre, et qu'on paie à chaque pose
d'un hôte et à chaque réouverture. À mesurer étape par étape, sur une copie.

## Le rejeu reproduit et mesuré hors service (cœur c++, 1er et 2 décembre 2026)

Sur une copie de code-principal (1,5 Go, copie des mesures du 23 novembre), moteur de master `620116b200` bâti en
RelWithDebInfo à luciepc (`~/git_workspaces/coeur/01-12-2026-rejeu`), sous `poste cpu`. Journaux :
`~/.cache/rag3db-moteur-notes/rejeu/` à luciepc.

- **Sans journal, l'ouverture du moteur prend 166 ms**, deux requêtes comprises. Les 35 s de réouverture mesurées le
  21 novembre (« Le coût de l'ouverture elle-même ») ne viennent donc pas du moteur : elles sont à l'hôte (plein
  texte, état de rag3weaver). Elles sont à confier séparément, côté produit.
- **Avec un journal de 12,9 Mo**, fabriqué par la création de 3 000 morceaux de 768 dimensions sous l'index vectoriel
  (point de reprise automatique coupé, processus tué ensuite), **l'ouverture prend 1 505 s (25 min)**. Créer ces mêmes
  morceaux en direct avait pris 259 s.

**Où part le temps** (740 échantillons de pile, `eu-stack` toutes les 2 s, le moteur lancé par une enveloppe
`prctl(PR_SET_PTRACER, ANY)` pour être lisible malgré `ptrace_scope=1`) :

| Phase | Part |
|---|---|
| Maintenance HNSW rejouée : `WALReplayer` → `Transaction::commit` → `NodeTable::commit` → `OnDiskHNSWIndex::commitInsert` → `insertToLayer`, puis `keepFormerNeighboursReachable` et `keepNodeReachable` | 84 % |
| `RelTable::updateRelOffsets` → `LocalRelTable::getChunkedGroupAndRow`, au commit des arêtes du graphe | 15 % |
| Le point de reprise final | 0 % |

Dans les recherches HNSW, le calcul des distances n'apparaît presque pas. Plus de 70 % des échantillons sont dans
`OnDiskEmbeddings::getEmbedding`, qui reconstruit l'état de lecture du groupe de nœuds
(`NodeGroup::initializeScanState` : des `SegmentState` alloués puis détruits, la copie des métadonnées de compression)
dès que le vecteur lu change de groupe ou de source (validé ou non validé). Une recherche saute de voisin en voisin à
travers tous les groupes : la reconstruction a lieu presque à chaque vecteur lu.

**Le correctif en cours (cœur, accord de c7)** : garder un état de lecture par groupe et par source, invalidé dès qu'il
pourrait mentir (écriture dans le groupe, fin de transaction, point de reprise). Conditions : un témoin de justesse
(un vecteur écrit dans la transaction, lu après un autre du même groupe), la parité au bit près du graphe construit et
des recherches, le compteur de reconstructions en témoin rouge, et le temps du rejeu avant et après. Ensuite,
`LocalRelTable::getChunkedGroupAndRow` (15 %).

## Les 35 s de l'hôte, mesurées sur une copie (2 décembre 2026)

`code-principal` de luciepc fermé proprement (point de reprise, `.wal` vide), copié par reflink (3,1 Go), rouvert : il
répond en 15,5 s. Sur la copie, par un hôte à part (une copie par relevé), l'ouverture prend :

| relevé | conditions | ouverture |
|---|---|---|
| 1 (01:12) | | 14,97 s |
| 2, 3 (01:22, 01:31) | | 3,13 s ; 3,89 s |
| 4 (01:35) | pages de la copie évincées du cache | 3,29 s |
| 6 (02:06) | après 30 min sans ouverture, sans embarqueur | 2,63 s |
| 5 (02:36) | après 30 min sans ouverture, avec l'embarqueur | 3,80 s |

Les ~3 s se partagent entre la reprise du moteur (`recover`, `readCheckpoint`, `returnOwnerlessPages`, qui relit les
pages de débordement de l'index de clés primaires) et une requête d'agrégat de rag3weaver (piles par `eu-stack`).
**Les deux ouvertures lentes (00:42 en service, 01:12) restent inexpliquées** : ni le disque froid de la copie, ni
l'inactivité ou l'absence du service d'embarquement, ni l'arborescence de travail froide, ni le balayage des caches
d'index morts, ni la charge du poste ne les reproduisent. Journaux et piles : `~/.cache/rag3weaver-build/
mesure-ouverture-code-principal-20261202/` à luciepc ; la copie jetable est effacée.

**Le défaut 3 est corrigé** (lot `opening-says-its-steps`) : l'hôte écrit chaque étape de l'ouverture avec sa durée et
le total, et une ligne « [ouverture] LENTE » au-delà de `opening.warn_after_ms` (10 000 par défaut), qui nomme l'étape la
plus longue. La prochaine ouverture lente se lira ainsi.


## Reprise moteur sur PC, 3 décembre

Voir `docs/coeur-cpp/03-12-2026/01-reprise-sur-luciepc.md`. Rapport2décembre/Reprendre et pousseur relus. Lot cache repris sur branche personnelle PC `cx-core-replay-pc-20261203`, arbres C++ identiques àd443/moteur4fa, ancien arbre/proofs/fichiers non suivis préservés. Seules qualifications vector/e2e manquantes sont prévues, sans rebuild, nouveau rouge fictif ou copie vers tablette. Résultat à consigner avant toute livraison ; ticket global reste ouvert.

La reprise PC du3décembre a exécuté les phases manquantes une fois : vector74passés+1installateur historiquement désactivé, puis e2e1552passés/1rouge connu DropNodeTableReclaim/315sautés après fail_fast/258désactivés. Les deux refus sont diagnostiqués dans le rapport cœur03-12 et les tickets concernés ; aucun résultat sauté n'est vert, aucune répétition des phases antérieures. Code/doc poussés sur cx-core-replay-pc-20261203, preuves uniquement PC, poste rendu. Le cache reste non déposé/non livrable et le présent ticket ouvert.
