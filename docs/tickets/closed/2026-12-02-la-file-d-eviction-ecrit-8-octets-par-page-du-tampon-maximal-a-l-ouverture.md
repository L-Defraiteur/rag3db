# La file d'éviction écrit 8 octets par page du tampon maximal dès l'ouverture d'une base

- **État** : corrigé (5 décembre 2026, branche `eviction-queue-untouched-2`)
- **Famille** : moteur
- **Gravité** : mémoire ; une base vide prend 1/512 de son tampon maximal en mémoire résidente, soit 150 Mio par base au défaut du moteur sur un poste de 96 Go
- **Atteignable en service** : oui. Chaque base ouverte, surtout au défaut du moteur (80 % de la mémoire), ce que rag3weaver garde pour les bases en mémoire (`in_memory_choice`)
- **Touche rag3weaver** : oui, à chaque base ouverte, et d'autant plus qu'il en ouvre beaucoup
- **Signalé par** : la mesure des 87 Mio par base ouverte (2 décembre 2026)
- **Pour** : le moteur, son gestionnaire de tampon

## Le constat

Un programme qui n'appelle que l'API C (`rag3db_database_init`, puis `rag3db_connection_init`, rien d'autre) ouvre des
bases vides dans un même processus, et lit son `/proc/self/smaps`. Lib épinglée 2589c50f6b, luciepc (93 Gio, 24 cœurs).

| tampon maximal | RSS d'une base | pente par base (1 à 20 bases) |
|---|---|---|
| défaut (80 %, 76,6 Gio) | 161,6 Mio | 150,6 Mio |
| 16 Gio | 43,9 Mio | |
| 8 Gio (la règle de rag3weaver) | 27,3 Mio | 16,9 Mio |
| 4 Gio | 19,9 Mio | |
| 1 Gio | 13,9 Mio | |
| 256 Mio | 12,0 Mio | 1,4 Mio |
| 16 Mio | 11,5 Mio | 1,0 Mio |

Au défaut, tout l'écart tient en **un seul mapping anonyme de 153 296 kio, entièrement touché** (`Private_Dirty`).
Il disparaît à 16 Mio de tampon. La pente est de 2 Mio par Gio de tampon maximal, soit 8 octets par page de 4 Kio.

Le reste est à sa place :

- **les fils** : 24 par base (`max_num_threads` suit les cœurs), soit 481 fils pour 20 bases. Leurs piles sont
  réservées mais non touchées : un fil (`max_num_threads = 1`) ou 24 donnent le même RSS ;
- **la région virtuelle** de `max_db_size` (8 Tio) : de l'espace d'adresses, pas de RSS ;
- **l'extension vector** : 6 Mio au premier chargement (la lib), puis 1 à 2,3 Mio par base.

## La cause

`BufferManager` construit `evictionQueue{bufferPoolSize / RAG3DB_PAGE_SIZE}` (`buffer_manager.cpp:70`).
`EvictionQueue` alloue `std::make_unique<std::atomic<EvictionCandidate>[]>(capacity)` (`buffer_manager.h:64-68`). Un
`EvictionCandidate` fait 8 octets, et sa valeur par défaut est `EMPTY = {UINT32_MAX, INVALID_PAGE_IDX}` : elle
n'est pas nulle. Chaque case est donc écrite à la construction, et toutes les pages du tableau sont touchées, une
case par page que le tampon **pourrait** un jour tenir. Le coût est compté dans `usedMemory` (`buffer_manager.cpp:71`),
mais il est payé d'avance, même pour une base vide qui ne tiendra jamais une page.

## Une piste

Coder la case vide par zéro (par exemple, l'indice du fichier plus un), et allouer le tableau à zéro sans l'écrire
(`calloc`, ou `mmap` anonyme) : le noyau ne donne une page qu'au premier remplissage de la file. Le RSS suit alors les
pages réellement en mémoire, et non le tampon maximal. Une autre voie est un tampon partagé entre bases ; c'est la
conception en cours du moteur multi-bases.

## Ce que la mesure ne couvre pas

- **les 87 Mio d'embarquement** : sous la règle de rag3weaver (8 Gio), une base vide sur disque prend 17 Mio, et
  19 Mio avec l'extension vector. Le reste vient de rag3weaver, ou de bases en mémoire au défaut du moteur
  (150 Mio à luciepc, 194 Mio à la tablette) ;
- **l'extension fts**, absente du magasin de libs ;
- **la file de pages du WAL**, que l'API C ne règle pas.

Programme et relevés : `~/.cache/rag3weaver-build/mesures-hotfixs/memoire-87/` à luciepc (`memoire.c`).

## Reprise du 2 décembre après départ de Lucie

Rapport01/sectionReprendre relu ; queue/log/landed LuciePC contrôlés : ticket
PR1130 et rapportPR1140 fusionnés, aucun lot moteur de cette session en file.
HEAD1757540d64 propre/origin identique. Les trois rouges efc017 acquis restent
intacts (65752Kio ajoutés). Validation tête1757540 : build23étapes réussi,
3exacts verts/0skip sous poste cpu32G dans dossier NEUF
~/.cache/rag3weaver-build/mesures-hotfixs/file-d-eviction-reprise-02dec-01.

Réserve source avant livraison : calloc ne construit pas les std::atomic de
la représentation inachevée. Remplacer le stockage par candidats implicit-lifetime
et accès std::atomic_ref C++20, alignement/taille/lockfree vérifiés, sans boucle
écrivant la queue à l'ouverture. Garder les8octets et codagecomplémenté. Références
primaires : https://eel.is/c++draft/intro.object et atomics.types.generic.
Le vert mémoire n'est pas à lui seul une qualification de durée de vie/concurrence.
Correctif à compléter puis témoins ciblés et passe C++ de tête ; rien encore
intégré, aucune lib magasin modifiée. ChampsSTRUCT attendent toujours Lucie.

Validation0fba9119c7 : compilation ROUGE avant tout cas, un deuxième accès
_candidate.load() oublié dans tryEvictPage:458. Cause source identifiée,
remplacée par atomic_ref comme les autres accès ; aucun vert natif transféré.
Bruts préservés dans file-d-eviction-reprise-02dec-02/build.log ; pas de rejeu
sans correction. clang-format18.1.8 obtenu via uvtool isolé ; écarts de format
diagnostiqués/diff conservé dans ce même dossier avant format pur.

## Diagnostic du 3 décembre, avant nouvelle qualification

[Phases réelles et contrats des refus](../03-12-2026/01-diagnostic-de-la-passe-file-d-eviction.md).
Sur sourcea57, J03 : témoinRSS1 et BM8verts ; transactions417réellementpassées,
2utilitairessautés+1mesureDISABLED nonqualifiés, contrôleXMLrefusé et préservé.
Pas de rejeu417. J04 : identité nativeCSVcomplète et classementknown-red1/1
aboutis ; vectorXMLtests0 (pas de failure produit acquise), e2egénérauxNONDÉMARRÉS.
Cause du secondrefus identifiée dans lanceur : --gtest_filter=* initial omis,
argv[1]=optionXML ne déclenche pas l'enregistrement du runner. Correction de
recette seulement à figer avant relance des phases nonjouées, aucun rebuild ou
assouplissement de l'oracle cas>0. J03/J04restentROUGESimmuables ; libGinstallée
conservée, aucun dépôt moteur/intégration sans preuve et coordination.

Recette corrigée source-publiée avant qualification sous
03-12-2026/tools/eviction-queue-remaining.sh : filtreargv1, XMLensuite, native
failfast, cas>0 et aucun skip/disabled/error ; sourcea57 et empreintesJ04inchangées
exigées, dossierneuf, ni build ni rejeutransactions/known-red ni mutationSDK.
Syntaxebashseulecontrôlée àpublication ; pas encore résultat de ces phases.

J05recette2538 : vector74réelsPASS/0failure/error/skipped en44.207s ;1entrée
small.DISABLED_InstallOfficialExtension -SKIPdanssource resteNONQUALIFIÉE.
Contrôleurdisabled0=>ROUGEvectorXML préservé ; e2egénérauxNONDÉMARRÉS.
Ne rejouer ni417transactions ni74vector. Avant e2egénéral : inventaire natif
préinvocation, désactivés nommés explicitementnonqualifiés, contrôle de tous
les noms exécutables/états. Aucun serviceHTTP ajouté ni SDK modifié.

Recette e2egénéralseul prépubliée (tools/eviction-queue-general-e2e.sh), avant
inventaire/exécution : empreinteELFJ04, liste native indépendante AVANT invocation,
tousnoms uniques/nombre>0, désactivés nommésNONQUALIFIÉS puis comparaisonXML
exhaustive des seuls cas exécutables ; aucun skip/échec admis. Pas de rejeu417,
74vector ouknown-red, ni build/SDK/service. J03/J04/J05restentimmuablesROUGES.

## Premier diagnostic natif J06,3décembre

E2e XML/inventaire rapprochés :1552passés,1failureDropNodeTableReclaim,
315sautésparfail_fast APRÈScet échec,258désactivés préinventoriés ; aucun nom
manquant/ajouté/doublé. Assertionnum_pages<=s.numPagesFalseattenduTrue après
DROP/recreate/COPY/checkpoint, mêmesymptôme déjà au ticket cœur14novembre
`2026-11-14-apres-un-drop-la-table-recreee-ne-reemploie-pas-les-pages-rendues`.
Pas de nombres de pages dans les bruts, pas de causalité/régressionRSS ou
corruption acquise. Les3films sont vérifiés ensuite sur nom/longueur seulement.
[Diagnostic/limites/qualification](../03-12-2026/01-diagnostic-de-la-passe-file-d-eviction.md).
Archive43fichiers184711910B surPC+tablette, SHAmanifestabbdd2d6...dd5e7a,
43réempreintes locales sansécart. PremiersverdictsROUGE etJ06conservés. Aucun
rejeu/calculnatif/build/SDK/master ; G informé pour arbitrage de qualification,
libinstalléeconservée. Ticket resteOUVERT,315+258NONQUALIFIÉS ; aucuneexception
historique convertie en dérogation neuve ni nouvelle qualification moteur.

## Reprise après levée de pause depuis l'app, LuciePC exclusivement

[État de reprise et dépendances](../03-12-2026/02-reprise-sur-luciepc-et-dependances.md).
Worktree propre, HEAD4a97561526031abbef3639d2aadfdb0869b57ff8 == tête distante
vérifiée ; lot non intégré. Master fraisae0c379e21f1895c1f58032ba5c178e8f959b489
conserve le ticketcœur14nov réemploi despages OUVERT. Qualification complète
non acquise : arbitrage propriétaire/résolution de ce rouge et périmètre des
315cas encore non jugés nécessaires avant suite. Pas d'exception historique
appliquée, pas de passe identique relancée. Libfc64installée conservée ; aucun
build/test/archive/transferttablette/nettoyage à cette reprise. Ticket ouvert.

## Le correctif

Un candidat range ses deux indices complémentés : la case vide `{UINT32_MAX, INVALID_PAGE_IDX}` vaut zéro bit à
bit. Le tableau vient de `calloc`, n'est jamais écrit à la construction, et se libère par `free`. Ses candidats sont
des objets ordinaires (implicit-lifetime), et chaque accès concurrent passe par `std::atomic_ref`. Des static_assert
vérifient 8 octets, l'alignement, un accès sans verrou, et EMPTY nul. Les pages de la file restent ainsi des pages
zéro du noyau jusqu'à ce qu'un candidat y soit écrit. Rien d'autre ne change : capacité, insertion, parcours,
éviction, et `usedMemory`.

**Le témoin** : `EvictionQueueResidentTest.AnEmptyDatabaseDoesNotTouchItsEvictionQueue` ouvre une base vide à 32 Gio
de tampon, sous un plafond de 16 Mio de mémoire résidente ajoutée. Il est rouge sur efc017258f (65 752 kio ajoutés,
3 fois sur 3), et vert avec le correctif (3 fois sur 3 sur 1757540d64, puis sur a57fe60a6b, la source reposée
telle quelle sur master). La passe complète de la source reposée est dans le rapport du lot.
