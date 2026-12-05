# Les index de clé primaire réservent plusieurs Mio par table vide

- **État** : corrigé (5 décembre 2026, branche `pk-index-empty-table-memory`)
- **Pour** : cœur C++ / hotfixs pour départager et corriger les réserves des index ; embarquement porte le profil backend et les témoins d'intégration
- **Famille** : produit
- **Gravité** : moyenne ; coût par table et par base, même sans données, incompatible avec de nombreuses petites bases ouvertes
- **Atteignable en service** : oui, ouverture d'un backend avec ses tables et index de clé primaire
- **Touche rag3weaver** : son ouverture déclenche les allocations ; sites principaux dans le moteur, pas un nouveau mécanisme de cache Rust

## Constat reproduit

Parent : `2026-12-02-une-base-ouverte-tient-environ-87-mio-quel-que-soit-son-tampon.md`
(lot emb-nect4r-mesure-bases encore en file lors de la reprise).
Rapport : `docs/embarquement/02-12-2026/02-reprise-profil-memoire.md`.

Sonde publiée27929ef061462de5e66ae2d9ad0e16e184208ee9, rebâtie sur luciepc
contre lib fc64aca6f33a64e40ac4ed1b296629ef2fa6e2c5 ; Massif3.25.1,
MALLOC_ARENA_MAX=1, RAG3DB_MAX_DB_SIZE=1GiB, posteCPU16G/swap0.
Build rc0 puis sonde rc0, un test explicitement joué,23.84s ; ce n'est pas
un témoin de budget mémoire. Le passage préalable au mauvais couple SDK
est conservé rc101 et ne fournit aucune mesure du backend.

Instantané détaillé9 de Massif : heap747133719octets. Cinq branches racines
non recouvrantes liées aux index PK totalisent540599576octets (515.56Mio).
Les piles passent par PrimaryKeyIndex::createNewIndex ; dix BufferManager
sont alors alloués. C'est un instant de l'ouverture des bases neuves, pas une
moyenne exclusive ni une mesure RSS native stabilisée après l'étape entière.

- HashIndex<string>::HashIndex :111550464octets sur chacune de deux branches.
- MemoryManager::mallocBuffer, dont la branche InMemHashIndex<string> :107412240octets.
- DiskArrayCollection::addDiskArray :105212856 et104873552octets.

La branche MemoryManager comprend457488octets dont l'origine est sous le seuil
Massif ; la borne basse attribuée aux PK est540142088octets (515.12Mio).
Manifeste des17bruts sur deux hôtes :
e5134965d2b203fe887cd3ed9622e9714863a23e35f11c1fa8715980dcaa16d4.

La dominante d'allocation est donc nommée. Cela ne démontre ni l'absence de
tout coût Rust ni l'attribution exhaustive du chiffre RSS historique~60Mio.
La file d'éviction C++ est une autre réserve suivie par hotfixs ; elle figure
séparément dans la branche BufferManager du profil.

## Mécanismes à départager (source exacte fc64)

1. PrimaryKeyIndex::initOverflowAndSubIndices crée256 HashIndex par table,
   même vide (`src/storage/index/hash_index.cpp`). Chacun crée un stockage
   local dont InMemHashIndex alloue d'emblée au moins une page de slots.
2. Deux DiskArray par sous-index ; DiskArrayInternal contient PIPUpdates,
   dont `optional<PIPWrapper>` réserve sa place inline, PIP faisant une page,
   même quand optional est vide (`src/include/storage/disk_array.h`).
3. DiskArrayCollection::addDiskArray calcule `pageIdx = numHeaders %
   HeaderPage::NUM_HEADERS_PER_PAGE` après incrément, tandis que getDiskArray
   adresse les pages par quotient et les headers par reste. Le profil
   confirme des allocations sur ce site ; l'incohérence de calcul est une
   piste distincte à éprouver, **pas une corruption de données déjà démontrée**.

## Travail attendu et critères de fin

Préserver les bruts r1/r2 sous
`~/.cache/rag3weaver-build/emb-backend-heap-20261202-r{1,2}` à luciepc.
Avant fix, témoins rouges sur les primitives réelles : tables PK vides,
frontières de pages du DiskArrayCollection, checkpoint/reopen/rollback,
puis croissance des partitions et collisions. Comparer les allocations
vivantes à contenu équivalent, pas seulement le RSS retenu par l'allocateur.
Éviter toute modification de format ou de garantie transactionnelle implicite.

Choisir une réservation à la demande qui conserve les invariants de lecture,
écriture, checkpoint et reprise ; reprofiler la même ouverture et fixer
ensuite le budget d'intégration. Aucun seuil arbitraire ni faux vert de sonde.
Coordination avec hotfixs avant édition du moteur, lib nouvelle validée par
sa procédure, puis témoin backend et suites requises au pousseur. Ce ticket
ne clôt ni le parent~87Mio ni le chantier moteur multibases.

## Le correctif, côté moteur (5 décembre 2026)

**La mesure native** (API C seule, lib 2589c50f6b, tampon de 256 Mio) : **5,25 Mio de mémoire résidente par table de
nœuds vide**, que la clé soit INT64 ou STRING, plus environ 12 Mio à la première table. Les ~25 Mio par table de
Massif étaient gonflés par l'outil. Un backend vide de deux entités crée 11 tables de nœuds : 11 × 5,25 Mio,
plus environ 19 Mio pour le moteur seul, font les ~79 Mio mesurés par base.

**Les trois réserves**, par index (256 sous-index de hachage), et ce qui les corrige :

- **~2 Mio, des pages d'en-têtes en double.** `DiskArrayCollection::addDiskArray` calculait la page d'un nouvel
  en-tête par un modulo du compte après l'incrément, quand `getDiskArray` l'adresse par quotient et reste. Chacun des
  254 premiers appels allouait une page d'en-têtes de lecture et une d'écriture : 255 pages de chaque sorte, là où les
  512 tableaux d'un index en demandent 3. Le point de reprise les écrivait aussi sur disque (~1 Mio par table).
  `addDiskArray` adresse maintenant par quotient. Une base écrite avant garde ses pages : elles sont lues entières, et
  adressées comme avant.
- **~2,1 Mio, une page de PIP en ligne.** Chaque tableau sur disque (`DiskArrayInternal`, 512 par index) gardait un
  `std::optional<PIPWrapper>` d'une page. C'est maintenant un `std::unique_ptr`, alloué à la première mise à jour du
  dernier PIP.
- **~1 Mio, une page de stockage local.** Chaque sous-index allouait et initialisait une page de cases
  (`InMemHashIndex`) à sa construction. `HashIndexLocalStorage` ne crée plus son `InMemHashIndex` qu'à la première
  insertion, sous le verrou exclusif ; les lectures, sous le verrou partagé, prennent un index absent pour un index
  vide, et `clear()` le libère.

**Le témoin** : `PkIndexResidentTest.AnEmptyNodeTableCostsLessThanOneMiB` ouvre une base, crée une table, puis
vingt tables vides, et borne la pente à 1 Mio par table. Il est rouge sur 2c51fc884e (5 374 Kio par table, 3 fois
sur 3), et vert avec le correctif (3 fois sur 3).

**Ce qui reste hors de ce lot** : le budget mémoire d'une base de rag3weaver (le témoin d'embarquement), et les tables
de morceaux d'une entité sans plein texte (ticket de rag3weaver). À la réouverture, `NodeTable` construit encore un
index neuf avant de charger celui du disque ; c'est un pic passager, sans surcoût résident.
