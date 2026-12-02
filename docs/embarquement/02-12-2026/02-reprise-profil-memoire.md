# Reprise de l'embarquement : profil du tas d'un backend

2 décembre 2026, reprise autorisée par Lucie après lecture sur origin/master de
`docs/orchestration/02-12-2026/03-passation-a-codex.md` et du rapport embarquement
`01-rapport-de-la-session.md`, sections Reprendre, En cours et Tickets ouverts.

## Périmètre

Premier travail : nommer les allocations correspondant aux ~60 Mio supplémentaires
observés à l'ouverture d'un backend, au-delà du moteur seul. Ticket existant :
`docs/embarquement/tickets/2026-12-02-une-base-ouverte-tient-environ-87-mio-quel-que-soit-son-tampon.md`.
Ce ticket et les premières mesures sont encore portés par le lot en file
`emb-nect4r-mesure-bases`, tête12e2b752ade2a7a0f0c0c3fdff8d72962b4848a3.
Pas de redépôt ni mutation de ce lot. Les refus d'identifiants français avaient
été corrigés avant cette reprise. Le rapport du2 a atterri par PR1136,
commit1dded9a9e72477ca45f211e36caaca97c02ea242, ancêtre du master relu.

Le lot3 nect4r vient ensuite ; le service creux bge-m3 après ce lot. Aucun
provider, modèle, service7878/7879/7970, clé ou donnée en service touché.
Les décisions et gestes de sécurité réservés à Lucie restent en attente.

## Rouge diagnostiqué avant nouveau passage

Le binaire disponible de `sonde_memoire_d_une_base` était compilé contre la lib
2589c50f6bcdb556a13d8eb9eb88e19e19235098. La lib des passes courantes est
fc64aca6f33a64e40ac4ed1b296629ef2fa6e2c5. Le premier profil est refusé par
la garde d'identité de lib : rc101, une panique à « the engine opens »,
0test réussi/1échoué/0ignoré. Aucune base n'a été ouverte ; le fichier Massif
produit ne permet aucune attribution de la mémoire du backend.

Bruts conservés sur luciepc :
`~/.cache/rag3weaver-build/emb-backend-heap-20261202-r1/`, avec run.sh,
source.sha/status, input-sha256.txt, sdk-build-id.txt, poste.log, probe.log,
valgrind.log, massif.out et rc.txt. La recette r2 prévoit d'y préserver l'ancien binaire avant
rebâti ; SHA2563123f882dffefcd3258173fb484e9a85fac5ecaa281721a1e1d23b9e26b0f7e6.
Les anciens dossiers sonde-massif et sonde-memoire-massif, incomplets avant la
reprise, restent intacts. Pas de rejeu du couple incompatible ni de forçage de garde.

## Profil corrigé : recette et limites

Le passage r2 recompile uniquement la sonde contre la lib fc64aca6f33a64e40ac4ed1b296629ef2fa6e2c5,
avec `scripts/cargo_magasin.sh test --no-run --message-format=json`, le même
jeu large que son binaire précédent. Le binaire à profiler est extrait de
l'événement compiler-artifact de ce build, pas choisi par un glob ambigu.

- Source/worktree de sonde existant, propre à la reprise :
  `/home/lucied/git_workspaces/embarquement/02-12-2026-sonde-bases`,
  branche emb-sonde-bases-tenant, source publiée27929ef061462de5e66ae2d9ad0e16e184208ee9.
- Target existant de cette sonde :
  `~/.cache/rag3weaver-build/target-embarquement-sonde`,7Go lors du constat,
  sans partage avec un autre auteur ni création de target sur tablette.
- Bruts et données r2 :
  `~/.cache/rag3weaver-build/emb-backend-heap-20261202-r2/`.
- `poste cpu`, mémoire16G, swap0, quota/fils imposés par poste ; timeout externe
  2400s incluant l'attente, build1200s, profil600s, arrêts TERM puis KILL bornés.
- `RAG3DB_MAX_DB_SIZE=1073741824`, `MALLOC_ARENA_MAX=1` ; LD_LIBRARY_PATH et
  RAG3DB_LIBRARY_DIR visent le même identifiant complet du magasin, jamais courant.
- Cache et données de la sonde sont privés sous r2. Aucun nettoyage de cache
  partagé. La sonde ferme et enlève ses propres bases jetables selon son code.
- Massif : time-unit=B, max-snapshots80, detailed-freq1 ; un seul test explicite
  `--exact what_an_open_base_holds --ignored --nocapture`. Le test ignoré dans
  le catalogue est explicitement joué ici ; aucune assertion de budget mémoire
  n'existe dans cette sonde et une réussite ne qualifierait pas un tel budget.

Ce profil concurrent sous poste CPU ne fournit pas de durée de capacité fiable
ni une mesure RSS exclusive. Il sert à localiser les allocations du tas.
L'ancienne sonde ouvrait par Rag3dbConnection::new et n'appliquait donc pas le
buffer_pool du manifeste : son chiffre inchangé sous ce réglage ne suffit pas
à exclure le tampon moteur. Le ticket de la file d'éviction C++ est suivi
séparément par hotfixs ; aucune correction concurrente du moteur ici.


## État de reprise au premier dépôt de ce rapport

Le passage r1 est terminé rc101 et conservé. Le r2 attend encore son admission
CPU au moment de ce premier commit ; aucun profil du backend exploitable ni
correctif de mémoire n'est revendiqué. La priorité FIFO du poste est respectée.
Le site des ~60 Mio et le budget de régression restent à établir.

Worktree documentaire tablette :
`/home/lucied/git_workspaces/cx-emb-backend-heap-20261202-r1`, branche
`cx-emb-backend-heap-20261202-r1`, issue d'origin/master5985fe9e577cdfab56912eeca3bb048629c84c37.
Le worktree et les fichiers du lot de mesure déjà en file restent intacts.

Pour suivre sans lancer de nouveau travail : à luciepc, lire poste.log,
build.log/build-rc.txt puis probe.log/rc.txt dans le dossier r2 et
`~/.cache/rag3weaver-build/poste --qui`. Avant tout éventuel nouveau passage,
diagnostiquer un refus/timeout dans ces bruts et vérifier qu'aucun descendant
propre ne tourne encore. Pas de rejeu sur le seul constat d'un rc non nul.


## Résultat du passage corrigé

Build rc0 en1m05s, sonde rc0 en23.84s, un test joué/0échec/0ignoré.
Binaire choisi par compiler-artifact :
`sonde_memoire_d_une_base-e7e17a4350fc91c7`, SHA256
b3e8051f21c67f204184412da45fd80e08e414389c0991f2b46fffcd954a6fe0.
Lib SHA256ca01f34cd98ad93112f6d07de471a8f4f3653cb92529f1ee90ed2182bdf206c6 ;
extensionvector SHA256eb6096b6f01e750afb28e6b0e5337699680ba0706947bf4692154427705ae96a.
L'ancien binaire est désormais conservé dans r1/original-binary. Aucun source
produit ni sonde modifié ; le rebâti corrige le couple lib/binaire, pas la mémoire.

| Étape de sonde | Résultat observé sous Valgrind |
|---|---|
| A moteur seul,10bases |24.8Mio RSS supplémentaires/base |
| B moteur+extension,10bases |19.5Mio/base |
| C sans isContent | refus explicite d'Account, étape non mesurée |
| D backend vide,10bases |90.8Mio/base |
| E backend1000comptes,10bases |91.7Mio/base |
| F une écriture dans chaque base |26.8Mio supplémentaires/base |

Ces RSS incluent Valgrind ; pas des chiffres de capacité natifs comparables
sans réserve aux mesures de l'après-midi. Même l'étape C refusée n'est pas
qualifiée par le rc0 global de la sonde exploratoire.

Massif :77instantanés, pic62 heap1066846335octets. Ce pic mêle ouverture,
données et écritures ; il ne suffit pas à attribuer l'ouverture vide.
L'instantané9 montre heap747133719octets et dix BufferManager alloués.
Cinq branches PK non recouvrantes, avec createNewIndex dans les piles,
représentent540599576octets (515.56Mio) :
HashIndex111550464×2 ; MemoryManager/InMemHashIndex107412240 ;
DiskArrayCollection::addDiskArray105212856+104873552.
Le site dominant des allocations supplémentaires est donc l'index PK moteur.
La piste « bases mémoire ouvertes à côté » n'est pas établie par ce profil.
L'exhaustivité de l'écart RSS historique reste à juger séparément.

Nouveau ticket précis lié au parent :
`docs/embarquement/tickets/2026-12-02-les-index-de-cle-primaire-reservent-plusieurs-mio-par-table-vide.md`.
Il détaille256 sous-index/table, les pages initiales du stockage local,
le PIP optionnel inline et l'arithmétique suspecte d'addDiskArray, sans
prétendre une corruption acquise ni appliquer un fix moteur concurrent.
La suite consiste à coordonner les témoins primitifs et le correctif avec
hotfixs/cœur, puis fixer un budget backend après profil corrigé.


Les cinq branches sélectionnées totalisent540599576octets ; MemoryManager
inclut457488octets sous le seuil
Massif dont l'origine PK n'est pas résolue ; en les excluant, la borne basse
explicitement attribuée aux PK est540142088octets (515.12Mio). Ne pas compter
les frames imbriquées plusieurs fois et ne pas attribuer ce reliquat par supposition.

Bruts r2 sauvegardés sur les deux hôtes :17fichiers/7905415octets, manifeste
SHA256e5134965d2b203fe887cd3ed9622e9714863a23e35f11c1fa8715980dcaa16d4.
PC : dossier r2 ci-dessus ; tablette :
`~/.cache/embarquement-notes/backend-heap-20261202-r2/`,17tailles et SHA
revérifiés après copie. Le JSON de synthèse et le manifeste figurent aussi
à côté de ce rapport : backend-heap-summary.json/backend-heap-proof-manifest.json.
Ni le binaire~500Mio ni les bases privées ne sont commis dans Git.
Les deux passages sont terminés ; aucun profil ou rebâti propre encore actif.
