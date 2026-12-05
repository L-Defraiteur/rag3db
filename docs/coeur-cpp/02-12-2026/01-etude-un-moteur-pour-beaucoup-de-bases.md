# Étude : un processus qui porte des centaines à des milliers de bases rag3db (2 décembre 2026)

Demande de Lucie, relayée par c7 : « on n'y échappera pas, il nous le faut, sinon on ne sera pas scalable ». Une base
par tenant, des centaines à des milliers dans un même processus, à faible coût marginal, sur le modèle de PostgreSQL
(un serveur, beaucoup de bases). Cette page est l'étude et le plan ; un prototype sur une branche à moi prouve la
faisabilité. Rien ne part vers master avant que Lucie ait validé le plan ; rien vers les amonts Kuzu.

## 1. Ce que coûte une base aujourd'hui (mesure de hotfixs, 2 décembre)

Mesuré par l'API C, depuis le processus même, base vide ouverte, N bases :

| Composant | Coût par base | Nature |
|---|---|---|
| File d'éviction du gestionnaire de tampon (`EvictionQueue`, `buffer_manager.h:64-68`) | 1/512 du tampon maximal : **150,6 Mio** au défaut de luciepc, 16,9 Mio à 8 Gio, 1,0 Mio à 16 Mio | mémoire **touchée** : le tableau `atomic<EvictionCandidate>[bufferPoolSize/4096]` est écrit en entier à la construction, la case vide `EMPTY` n'étant pas nulle |
| Fils de l'ordonnanceur (`QueryProcessor`, `maxNumThreads`) | **24 fils** par base (481 pour 20 bases) | nombre de fils ; leurs piles ne sont pas touchées (aucun écart de RSS entre 1 et 24 fils) |
| Région virtuelle du tampon (`VMRegion`, `maxDBSize`) | 8 Tio | espace d'adresses seulement |
| Les index de clé primaire (`PrimaryKeyIndex::createNewIndex`) : 256 sous-index `HashIndex` par table, même vide, chacun avec ses deux `DiskArray` et une page de slots en mémoire | environ **51 Mio** par base (embarquement et Codex, profil Massif du 2 décembre ; ticket `docs/embarquement/tickets/2026-12-02-les-index-de-cle-primaire-reservent-plusieurs-mio-par-table-vide.md`) | mémoire allouée à l'ouverture, proportionnelle au nombre de tables à clé primaire |
| Le reste (catalogue, gestionnaire de mémoire, fichiers) | environ **1 Mio** | mémoire touchée |

Le plein texte (lucivy) n'explique qu'environ 4 Mio par base (lucivy, 2 décembre). Conclusion : **la file d'éviction,
les fils et les index de clé primaire font le coût marginal d'une base** ; le reste est petit. Les deux premiers
tiennent au tampon et à l'ordonnanceur, que l'`Engine` partage ; le troisième est propre à chaque base (ses tables)
et ne se partage pas : il se rend paresseux (lot M0b). Les deux tiennent au gestionnaire de tampon et à
l'ordonnanceur, aujourd'hui créés par chaque `Database` (`Database::initMembers`, `database.cpp:193-200`).

## 2. Comment font les moteurs établis

- **PostgreSQL.** Un serveur (le postmaster) et une mémoire partagée unique : `shared_buffers` sert toutes les bases
  du cluster. Une page est désignée par (tablespace, base, relation, bloc) : son étiquette porte la base, et
  l'isolation tient à ce que chaque requête ne lit que les relations de sa base (le catalogue est par base,
  `pg_class` de chaque base). Le WAL est commun au cluster ; les points de reprise aussi. Un processus par connexion,
  attaché à une seule base.
- **DuckDB.** Une `DatabaseInstance` porte **un** `BufferManager` (plafond `memory_limit` global), **un**
  `TaskScheduler` et le catalogue des fonctions ; chaque base attachée (`ATTACH`) a son `AttachedDatabase` : son
  `StorageManager` (fichier et WAL à elle), son catalogue, son gestionnaire de transactions. Le tampon range les
  blocs par `BlockHandle` propre à chaque fichier ; l'éviction est commune.

Ce que nous retenons : le modèle de DuckDB, plus proche de notre code. **Un tampon, une file d'éviction, un
ordonnanceur pour le processus ; fichiers, WAL, catalogue, verrous et transactions par base.** Le WAL commun de
PostgreSQL n'est pas retenu : il lierait les reprises des tenants entre eux.

## 3. La conception proposée

### Un `Engine` partagé

Un objet neuf, `Engine` (C++ : `main::Engine`), crée et possède :

- **le gestionnaire de tampon** (`BufferManager`), avec **une** file d'éviction et **un** plafond global
  (`bufferPoolSize` de l'Engine) ; son fichier de débordement vit dans un dossier de l'Engine ;
- **l'ordonnanceur** (`QueryProcessor` et ses `maxNumThreads` fils), partagé par toutes les bases ;
- plus tard, si la mesure le justifie, le catalogue des fonctions intégrées.

### Ce qui reste par base

Une `Database` ouverte **dans** un Engine garde : son chemin, son système de fichiers virtuel, son fichier de données et
son verrou d'écrivain, son `StorageManager` (pages, WAL, fichier d'ombre), son `Catalog`, son `TransactionManager`
(verrous, transactions, points de reprise), son `MemoryManager` (qui tire ses pages du tampon partagé), ses
extensions. **Aucune requête ne traverse deux bases** : une connexion est liée à une base, comme aujourd'hui.

### L'isolation

- Une page en mémoire appartient à un **fichier** (`FileHandle`), et un fichier à une seule base. Une base ne
  connaît que ses propres `FileHandle` : elle ne peut ni lire ni écrire une page d'une autre.
- Le partage ne porte que sur des **cadres** (la mémoire) et des **fils** (le calcul). Un cadre rendu est remis à
  zéro avant réemploi par une autre base (à vérifier dans `VMRegion::releaseFrame` : `MADV_DONTNEED` rend une page
  nulle à Linux ; sinon, une remise à zéro explicite).
- Les témoins d'isolation (§6) font écrire deux bases en même temps et vérifient qu'aucune ne voit les lignes de
  l'autre, y compris après éviction et rechargement des pages.

### L'ouverture paresseuse et la fermeture des dormantes

Une base s'ouvre au premier appel qui la vise, et se ferme quand elle dort (aucune connexion depuis T). À la
fermeture : point de reprise, puis la base **rend ses cadres** au tampon partagé (`removeFilePagesFromFrames` pour
chacun de ses fichiers) et **libère ses emplacements de fichiers** (§4). Une réouverture d'une base proprement fermée
ne rejoue rien ; elle coûte la lecture de l'en-tête et du catalogue (mesuré à 166 ms pour 1,5 Go). Qui décide de
fermer : l'hôte (rag3weaver), qui sait quelles bases dorment ; le moteur offre `Engine::closeDatabase`.

### L'API

- **C++** : `Engine engine{EngineConfig{...}}; Database db{path, systemConfig, engine};`. Le constructeur
  d'aujourd'hui, `Database db{path, systemConfig}`, crée un Engine privé à la base : **l'usage d'une base seule ne
  change pas**.
- **C** : `rag3db_engine_init(config, &engine)`, `rag3db_database_init_in_engine(&engine, path, config, &db)`,
  `rag3db_engine_destroy`. L'ancien `rag3db_database_init` reste.
- **Rust** : `Engine::new(config)` puis `engine.open(path, config) -> Database<'engine>` ; `Database::new(path,
  config)` reste et crée son Engine.

## 4. Ce qu'il faut changer dans le gestionnaire de tampon

1. **Les emplacements de fichiers.** `fileHandles` est un vecteur où l'on ne fait qu'ajouter, et dont l'indice sert
   d'identité au fichier dans la file d'éviction (`fileHandles[evictionCandidate.fileIdx]`, lu sans verrou). Avec
   plusieurs bases, ouvrir une base pendant qu'une autre évince ferait réallouer ce vecteur sous un lecteur. Il faut
   des **emplacements stables** : un tableau de capacité fixe, l'enregistrement sous verrou, et, à la fermeture d'une
   base, ses emplacements **vidés et jamais réemployés** : une entrée restée dans la file pointe alors un emplacement
   vide, que l'éviction saute, et jamais le fichier d'une autre base.
2. **La file d'éviction** : une seule, celle du tampon partagé. Indépendamment, la case vide codée par zéro et le
   tableau alloué sans être écrit (calloc ou mmap) rendent sa mémoire paresseuse : utile même à une base seule
   (150 Mio de moins par processus au défaut).
3. **Le fichier de débordement** : un par Engine.

## 5. Les risques

- **Concurrence** de l'enregistrement et du retrait des fichiers avec l'éviction (§4.1).
- **Une base qui épingle** beaucoup de pages (une grosse transaction, un COPY) peut affamer les autres : le plafond
  est global. Mesure à faire ; plus tard, une part minimale par base active.
- **Points de reprise et WAL** restent par base : aucun changement de format. Un point de reprise d'une base ne doit
  pas attendre les autres (il n'y a pas de verrou commun aujourd'hui ; à vérifier qu'aucun n'apparaît).
- **Fermeture d'une base pendant une éviction** qui vise une de ses pages : l'éviction lit l'état de la page dans le
  `FileHandle` ; le retrait doit attendre ou rendre l'emplacement invisible avant de détruire le `FileHandle`.
- **Les extensions** : l'extension vector est chargée par base ; ses fonctions s'enregistrent dans le catalogue de la
  base. Rien de partagé à ce stade.

## 6. Les témoins (rouges d'abord)

1. **La file d'éviction ne coûte pas à l'ouverture** : RSS d'une base vide au tampon par défaut, rouge à ~150 Mio.
2. **Le coût marginal d'une base dans un Engine** : ouvrir 200 bases vides dans un Engine ; RSS par base sous un
   plafond (quelques Mio) et nombre de fils constant. Rouge aujourd'hui (pas d'Engine).
3. **L'isolation** : deux bases d'un même Engine écrivent en parallèle des clés identiques ; chacune ne voit que les
   siennes, avant et après une éviction forcée (petit tampon), et après fermeture et réouverture.
4. **La fermeture rend les cadres** : fermer une base libère ses pages du tampon (compte des cadres utilisés), et une
   entrée restée dans la file ne fait rien évincer d'une autre base.
5. **L'ouverture et fermeture répétées** de 1 000 bases ne font pas grandir le processus (emplacements, mémoire).

## 7. Le découpage en lots

| Lot | Contenu | Seul utile ? |
|---|---|---|
| **M0** | La file d'éviction paresseuse (case vide nulle, tableau non écrit ; lot de hotfixs, branche `eviction-queue-untouched-2`) | oui : 150 Mio de moins par processus |
| **M0b** | Les index de clé primaire : leur réservation à l'ouverture rendue paresseuse, sans changer le format ni les garanties de reprise (lot de hotfixs, accord du 5 décembre ; M1 et M2 ne touchent pas la réservation des index) | oui : environ 51 Mio de moins par base |
| **M1** | Les emplacements de fichiers stables dans le gestionnaire de tampon, le retrait à la fermeture | préparation |
| **M2** | L'`Engine` (tampon et ordonnanceur partagés), le constructeur `Database(path, config, engine)`, l'API C | le cœur |
| **M3** | L'API Rust (`Engine::open`), et l'hôte de rag3weaver qui ouvre ses bases dans un Engine | côté produit |
| **M4** | L'ouverture paresseuse et la fermeture des bases dormantes (hôte) | côté produit |
| **M5** | L'équité du tampon entre bases (part minimale, mesure de la famine) | si la mesure le demande |

## 8. Le prototype (branche `multibase-proto`, jamais vers master)

Il prouve M1 et M2 à l'os : un `Engine` qui possède le tampon et l'ordonnanceur ; trois bases ouvertes dedans, qui
écrivent et lisent ; la pente du RSS et du nombre de fils de 1 à 200 bases, avec et sans Engine ; un premier témoin
d'isolation. Ses chiffres viendront compléter cette page.
