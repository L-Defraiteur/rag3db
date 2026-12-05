# Note de conception : chiffrer chaque base rag3db avec sa clé (5 décembre 2026)

**Statut (5 décembre, décision de Lucie par c7) : pas de chiffrement pour l'instant.** Une base par client, isolée au
niveau applicatif. Cette note reste la référence pour plus tard (l'index hébergé de la ruche) ; **aucun des lots C1 à
C5 ne part maintenant**. Le fichier de débordement en clair a son ticket :
`docs/coeur-cpp/tickets/2026-12-05-le-fichier-de-debordement-garde-des-donnees-de-colonnes-en-clair.md`.

Demande de Lucie, relayée par c7 : chaque base chiffrée avec une clé par client (tenant), pas seulement le disque. La
trace de nect4r, puis l'index hébergé de la ruche, contiennent des requêtes et du code de clients. Cette note couvre
la partie du moteur (rag3db) ; lucivy (les segments du plein texte) et la brique de clé (mémoire) ont leurs parties,
résumées au §8 pour qu'on s'accorde à trois. **Pas de code avant que la note soit validée.**

## 1. Ce qui est décidé (c7, 5 décembre)

- **Le moteur ne connaît qu'une clé par base** : 32 octets, passés à l'ouverture, jamais écrits, ni dans un fichier,
  ni dans un journal, ni dans un message d'erreur.
- **Au-dessus du moteur**, la clé d'une base dérive de la clé du tenant (HKDF, avec l'identifiant de la base comme
  contexte) ; la clé du tenant est enveloppée par la clé racine (`KeyWrapper` de mémoire). Effacer la clé du tenant
  rend toutes ses bases illisibles d'un coup ; une base volée seule ne dit rien des autres.

## 2. Où passent les octets d'une base (repérage du 5 décembre, `src/` à master a40c05111d)

| Fichier | Écrit par | Lu par | Forme |
|---|---|---|---|
| la base (`<base>`) | le tampon (`FileHandle::flushPageIfDirtyWithoutLock`), des écritures directes de pages (`writePagesToFile` : colonnes compressées ou non, pages neuves d'overflow), la recopie des pages ombres (`ShadowFile::applyShadowPages`, `replayShadowPageRecords`), la page 0 à la création | le tampon (`FileHandle::readPageFromDisk`), des lectures en flux hors tampon (`BufferedFileReader` : en-tête, catalogue, métadonnées à l'ouverture ; `PIPWrapper` ; `readHeaderPage` du rejeu) | des pages de 4 096 octets, **pleines** : aucun octet libre par page |
| le journal (`.wal`) | `BufferedFileWriter`, en ajout seul, à des décalages non alignés, avec une somme de contrôle non cryptographique par enregistrement (`ChecksumWriter`) | `ChecksumReader` / `BufferedFileReader` au rejeu | un flux d'enregistrements |
| le fichier d'ombre (`.shadow`) | le tampon (ses pages), puis l'en-tête (page 0) et la queue des enregistrements en flux | la reprise après arrêt brutal, hors tampon | pages, puis un flux |
| le débordement (`.tmp`) | `Spiller::spillToDisk` | `Spiller::loadFromDisk` | pages de données de colonnes, **en clair aujourd'hui** |
| la queue écartée (`.wal.ecarte-*`) | `setAsideCutBytes` (copie brute) | personne | octets du journal |
| `.extensions` | `std::ofstream`, hors du système de fichiers virtuel | à l'ouverture | `nom<TAB>chemin` |

Aucun fichier de base n'est projeté en mémoire (mmap) ; les régions du tampon sont anonymes. **Toutes les lectures et
écritures de ces fichiers passent par `FileInfo::readFromFile` et `FileInfo::writeFile`** (`src/common/file_system/
file_info.cpp`), par le système de fichiers virtuel de la base. L'index vectoriel n'a pas de fichier à lui : ses
graphes sont des tables de relations, dans les pages de la base.

## 3. Où chiffrer : sous `FileInfo`, pas dans le tampon

Chiffrer dans le tampon (à `readPageFromDisk` et `flushPageIfDirtyWithoutLock`) laisserait en clair tout ce qui
passe à côté : les colonnes écrites directement, la recopie des pages ombres, le catalogue et l'en-tête lus en flux,
le débordement. Le seul passage commun est `FileInfo`. **Le chiffrement est donc une couche du système de fichiers
virtuel de la base** : quand une clé est donnée, chaque fichier de la base (base, `.wal`, `.shadow`, `.tmp`) est ouvert
à travers un `FileInfo` chiffrant, et le reste du moteur ne voit que du clair, aux mêmes décalages logiques
qu'aujourd'hui. Le format logique (pages, catalogue, enregistrements du journal) ne change pas ; seul change le
format physique des fichiers.

Deux formes physiques, selon la façon dont le fichier est écrit :

### 3.1 Les fichiers de pages (la base, `.shadow`, `.tmp`)

Une page logique de 4 096 octets reste une page physique de 4 096 octets, alignée : aucune page ne chevauche deux
secteurs. Son nonce et son étiquette d'authentification vivent dans une **page de métadonnées** : le fichier physique
est fait d'étendues de 127 pages de données suivies d'une page de 127 entrées de 32 octets (nonce de 12 octets,
étiquette de 16, 4 octets réservés). Surcoût en place : 1 page sur 128 (0,8 %).

- Lire la page logique *p* : lire sa page physique et son entrée, déchiffrer et vérifier. Une étiquette fausse est
  une erreur de lecture (`StorageException`), jamais une page rendue.
- Écrire la page *p* : tirer un nonce neuf, chiffrer, écrire la page puis l'entrée. Les écritures voisines d'une même
  étendue regroupent leurs entrées (une seule écriture de la page de métadonnées par lot).
- Une écriture en flux à un décalage non aligné (l'en-tête, le catalogue, la queue du `.shadow`) se fait par
  lecture-modification-écriture des pages touchées.

### 3.2 Le journal (`.wal`), en ajout seul

Réécrire une page déjà scellée pour y ajouter des octets risquerait, sur un arrêt brutal pendant l'écriture, de
perdre des enregistrements déjà validés dans cette page. Le journal chiffré est donc une **suite de trames** jamais
réécrites : chaque vidage (`BufferedFileWriter::flush`) écrit une trame `[longueur 4 octets][nonce 12][chiffré][étiquette
16]`. La lecture déchiffre les trames l'une après l'autre et rend le flux logique d'aujourd'hui. Les sommes de contrôle
du journal restent : elles disent un enregistrement coupé, l'étiquette dit une trame falsifiée ou coupée.

## 4. L'algorithme

**AES-256-GCM, un nonce aléatoire de 96 bits par écriture, une sous-clé par fichier et par génération.**

- Débit mesuré à luciepc (OpenSSL 4.1, pages de 4 096 octets, un cœur) : **AES-256-GCM 8,4 Go/s**,
  ChaCha20-Poly1305 3,8 Go/s. À 4 Kio par page, chiffrer ou déchiffrer une page coûte de l'ordre de la microseconde,
  très loin d'une lecture de disque.
- Le cœur embarque déjà **mbedtls** (`third_party/mbedtls`, AES et GCM compilés) : aucune dépendance nouvelle. Mais son
  chemin AES-NI est éteint (`MBEDTLS_AESNI_C` absent) : sans lui, AES en logiciel est dix à cinquante fois plus lent.
  Le premier lot l'allume (ou passe à l'AES de l'instruction VAES) et **mesure** le coût réel sur l'implémentation
  retenue, pas sur OpenSSL.
- La limite d'un nonce aléatoire de 96 bits est de 2³² chiffrements par clé. Une base de longue vie peut l'approcher
  (2³² pages de 4 Kio font 16 Tio d'écritures). La clé de chaque fichier est donc une **sous-clé** :
  `HKDF-SHA256(clé de la base, identifiant du fichier ‖ génération)`, la génération augmentant à chaque point de
  reprise. Elle est écrite en clair dans l'en-tête physique du fichier et liée aux données associées. Chaque sous-clé
  chiffre ainsi au plus les écritures d'une génération.
- **Données associées** de chaque page : le type du fichier, l'identifiant de la base, l'identifiant du fichier, le
  numéro de la page logique et la génération. Une page déplacée à un autre numéro, copiée dans un autre fichier ou
  une autre base ne se déchiffre pas. Pour une trame du journal : son décalage logique de début.
- Ce que l'authentification **ne** couvre **pas** : le retour d'une page à une version plus ancienne du même
  fichier, de la même génération (une restauration par quelqu'un qui écrit sur le disque). Le moteur n'a pas de
  référence de confiance hors du fichier pour le refuser. C'est hors du modèle de menace visé : le vol ou la lecture
  des fichiers, pas leur réécriture.

L'alternative AES-256-GCM-SIV (qui supporte un nonce répété) n'est pas dans mbedtls ; XChaCha20-Poly1305 (nonce de
192 bits) non plus. La sous-clé par génération obtient la même sûreté avec ce que le cœur a déjà.

## 5. L'en-tête physique et l'ouverture

Chaque fichier chiffré commence par une page physique en clair : un nombre magique, la version du format, l'algorithme,
l'identifiant du fichier, la génération, et un **témoin de clé** (une étiquette GCM calculée sur une chaîne fixe avec
la clé de la base). À l'ouverture :

- une base chiffrée ouverte **sans clé**, ou avec une autre clé : refusée par le témoin de clé, avant toute lecture du
  catalogue, avec un message qui ne dit rien de la clé ;
- une base **en clair** ouverte **avec** une clé : refusée aussi (pas de chiffrement silencieux à moitié) ;
- une base en clair ouverte sans clé : rien ne change.

Passer une base existante en chiffré se fait par l'outil d'export et d'import, ou par un outil hors ligne qui recopie
chaque fichier, jamais en place.

## 6. L'arrêt brutal

La reprise d'aujourd'hui tient, et se lit sous le chiffrement aux mêmes décalages logiques.

- **Le journal** : une trame coupée à la fin ne s'authentifie pas. Elle est traitée comme l'enregistrement coupé
  d'aujourd'hui : le rejeu s'arrête au dernier enregistrement valide, la queue est écartée (copiée telle quelle, donc
  chiffrée, dans `.wal.ecarte-*`). La coupe à un décalage logique au milieu d'une trame réécrit cette dernière trame
  raccourcie.
- **La base** : ses pages anciennes ne sont réécrites que par la recopie des pages ombres, que la reprise rejoue en
  entier depuis le `.shadow` si l'arrêt l'a interrompue. Une page à moitié écrite, ou écrite sans son entrée de
  métadonnées, est donc toujours réécrite avant d'être lue. Les pages neuves écrites avant un point de reprise
  inachevé ne sont désignées par rien.
- **L'ordre des synchronisations** ne change pas : le `fsync` de la base couvre ses pages de données et de
  métadonnées, avant la marque CHECKPOINT du journal.
- La différence visible : là où une page abîmée était lue sans rien dire, elle est maintenant refusée. Le témoin
  d'arrêt brutal le vérifie (§7).

## 7. Les témoins (rouges d'abord)

1. **Aucun clair connu sur le disque** : une base chiffrée écrit des chaînes repérables (des nœuds, une table de
   relations, un index vectoriel, un point de reprise, un débordement forcé par un petit tampon). Aucun de ses
   fichiers (base, `.wal`, `.shadow`, `.tmp`, queue écartée) ne contient une de ces chaînes. Rouge aujourd'hui.
2. **Pas d'ouverture sans la clé** : la même base, rouverte sans clé, avec une autre clé, ou en clair avec une clé, est
   refusée avant le catalogue ; avec la bonne clé, elle rend ses lignes.
3. **Une page déplacée ou altérée est refusée** : un octet changé, une page copiée à un autre numéro, ou une page d'une
   autre base posée à sa place font échouer la lecture, jamais une réponse fausse.
4. **L'arrêt brutal se rattrape** : les points de mort existants (`checkpoint-logged`, et un arrêt pendant la recopie
   des pages ombres) sur une base chiffrée, puis la réouverture avec la clé rend toutes les lignes validées.
5. **Le coût** : un lot de trace de nect4r (insertions, recherches, un point de reprise), avec et sans clé, même bâti,
   même machine, la part du temps passée à chiffrer relevée par échantillons de piles. Sans seuil fixé à l'avance :
   le chiffre est mesuré, puis on décide.

## 8. Ce qu'il faut des deux autres parties

- **La brique de clé (mémoire)** : rend au moteur les 32 octets de la clé d'une base, dérivés de la clé du tenant
  par HKDF avec l'identifiant de la base. Le moteur ne fait rien d'autre de la clé que la garder en mémoire le temps
  que la base est ouverte, puis l'effacer (mise à zéro à la fermeture).
- **lucivy** : un `Directory` qui chiffre les fichiers de segments. Il peut reprendre la même forme que le §3 (des pages
  de 4 Kio avec leurs entrées, pour les fichiers lus par décalage ; des trames pour les fichiers en ajout seul), la
  même dérivation de sous-clé et les mêmes données associées. La question propre à lucivy est le mmap : un segment
  projeté en mémoire ne peut pas être déchiffré à la volée par le noyau. Il faut lire et déchiffrer dans un cache,
  et en mesurer le coût sur les recherches.
- **L'API** : un champ de clé dans le constructeur complet de `SystemConfig` (jamais dans l'ancien, au symbole
  figé), dans `rag3db_system_config` de l'API C, dans `Database::new` en Rust, et pour une base ouverte dans un
  `Engine` (moteur pour beaucoup de bases), la clé reste celle de la base : l'Engine n'en a pas.

## 9. Le découpage en lots (après validation)

| Lot | Contenu |
|---|---|
| **C1** | Le `FileInfo` chiffrant pour les fichiers de pages, l'en-tête physique et le témoin de clé, AES-NI allumé dans mbedtls ; témoins 1 (pour la base), 2, 3 |
| **C2** | Les trames du journal, la coupe d'une trame ; témoin 4 |
| **C3** | `.shadow`, `.tmp`, la queue écartée ; témoin 1 entier |
| **C4** | L'API C et Rust, rag3weaver qui ouvre ses bases avec la clé de la brique de mémoire ; témoin 5 sur la trace de nect4r |
| **C5** | L'outil hors ligne qui chiffre une base existante |
