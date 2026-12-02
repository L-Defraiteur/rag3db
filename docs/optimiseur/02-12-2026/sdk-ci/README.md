# SDK moteur pour la CI privée nect4r — préparation seulement

Le plan `docs/nect4r/02-12-2026/01-le-plan.md`, dépendances, confie cet artefact
à Embar avec G. Ticket : `docs/optimiseur/tickets/2026-12-02-sdk-moteur-ci-nect4r.md`.
Embar conserve le backend, Cargo, le lock et le workflow privé. Rien ici ne les modifie.

## Pins distincts

| Objet | Pin |
| --- | --- |
| Source moteur | `2589c50f6bcdb556a13d8eb9eb88e19e19235098` |
| BUILD_ID | `rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF` |
| Préparateur et témoin qualifiés | `9550c418f7ccd200baaa2ec5927af416a575bad9` |
| Pont rag3weaver visé, qualifié par Embar | `e9a7e5b2b6f9675d4c91b300bcbba3a306609753` |
| Consommateur privé observé | `f9cb49ac8257eaffb6a09fdde75054fa40aa535f` |
| Manifeste du paquet, SHA256 | `215f8fd4845a7f9dee7cab03aa7ea0522d7984b567e50a23435579730ea44872` |
| Archive, SHA256 | `e3b2d9d1bc66a8e60a406563bcccb74497924a4b0ffab685e5ab2878c10f3b1e` |

Le pin du pont est une cible déclarée dans le manifeste : aucun pont Rust ni
rlib n'est distribué. Le témoin G ci-dessous est C++ ; l'aller-retour du backend
PreparedBackend/Directory de nect4r appartient à Embar. Ses qualifications ne
sont pas remplacées par cette sonde.

## Contenu minimal réellement exercé

`librag3db.so`, `rag3db.hpp`, `include/common/build_id.h`, `BUILD_ID`,
`libvector.rag3db_extension`, `LICENSE`, `NOTICE`, `sdk-manifest.json`.

Le mode partagé de `tools/rust_api/build.rs` lit le moteur et l'en-tête agrégé,
et le contrôle d'identité lit build_id.h. PreparedBackend charge vector même
pour le chemin lexical : il reste dans le paquet. Geo est exclu. Les notices
viennent du commit moteur, pas du dernier master. MANIFESTE du magasin n'est
pas exporté : il contient un chemin local ; le nouveau manifeste porte les
pins, les versions ABI requises et les SHA256, sans chemin de poste.

`sdk_ci.py prepare` ne fait qu'une copie privée neuve, sans appel à publier,
sans SDK installé, courant, registre de dépendances, clé ni service modifiés.
`verify` exige au CLI le SHA256 externe du manifeste, inventorie tous les
fichiers et refuse une empreinte, une identité, un lien ou un contenu étranger.
L'archive elle-même doit être comparée au SHA256 externe AVANT extraction.

## Preuves locales sur luciepc

Racine conservée : `~/.cache/rag3weaver-build/sdk-ci-nect4r-20261202-01/`.
Archive privée : `rag3db-sdk-2589c50f6b-linux-x86_64-glibc2.43.tar.gz`,
9 247 860 octets, tar ordonné, uid/gid/mtime fixes et gzip sans date.
Aucun asset publié ni fichier copié dans un magasin installé.

- Rouge source `119c175a08` : préparateur absent, assertion explicite du témoin.
- Source `9550c418f7` : 3 tests Python verts (inventaire, altération, pin externe,
  liens, fichier manquant, préparation existante conservée).
- Phase01 refusée avant copie : le premier pin de pont reçu était long de39
  caractères. Git et Embar ont confirmé le SHA complet ci-dessus. `preparation.log`
  reste rouge. La tentative de retrait de file est arrivée après sa fin ; la note
  initiale `cancelled-01.invalid.txt` est explicitement invalidée par `correction-01.txt`.
- `preparation-02.log` et `clean-load.log` : VERT. Compilation GCC16.2.1,
  RUNPATH `$ORIGIN/sdk`, capsule déplacée dans `relocated/`, puis bwrap : réseau,
  environnement, HOME et sources du poste absents ; `/usr` fournit seulement
  le runtime, SDK en lecture seule sous `/work/sdk`, base NEUVE sous `/tmp`.
  Pas de LD_LIBRARY_PATH : le RUNPATH relatif suffit. Le témoin lit BUILD_ID
  dans le moteur, compare l'en-tête, charge vector, écrit 9007199254740993,
  ferme, rouvre, relit exactement et exige les deux mappings sous `/work/sdk`.
  Tampon128Mio, deux threads, une base ; aucune mesure de capacité déduite.

| Preuve immuable | SHA256 |
| --- | --- |
| preparation.log (rouge39) | be5833a97328bcbb1fbcb5b625dae28de810adb438ac4ee1397f8f82db95c309 |
| preparation-02.log | 8689b0b6ffb7c7cc66d59d43c0658f3d8ce2008ce0311c017ba62ad285b3016a |
| clean-load.log | ce270d381f117e2e1cbf6942064e95493e588c28dd7f2a94456be521bc050596 |
| Binaire déplacé load | 4c577012d879f52957da6558a87a65cc587f41eda9b818f3f338dc549912e0df |
| librag3db.so préparée | f331f8dd300993d51a7f290ba315ff39b7b2108fa8a3198cc2d82491d0714712 |
| vector préparée | f06a9498a0e6c595dc1ab93051b66f4dbb9add8599be74bfdb4ba2cd879d6ab8 |

La même archive a ensuite été consommée depuis zéro : SHA256 externe vérifié,
extraction dans `from-archive/sdk`, manifeste vérifié, même binaire déplacé et
réexécuté en bwrap sans accès au SDK installé. `from-archive.log` termine par
`SDK_LOAD_REOPEN VERT` ; SHA256
`3c10c76253199139ede9095cef70b9e772c941d57e542889ec977432c7215953`.
Ce vert porte bien sur les octets de l'archive proposée à publication.

## Compatibilité et contre-témoin

Ce paquet requiert notamment GLIBC_2.43, GLIBCXX_3.4.32 et CXXABI_1.3.15.
Une réussite sur luciepc ne qualifie pas un runner différent.

Conteneur existant Bookworm, image
`sha256:0bfae6333a5733010a30856cd2dadea03d72d289759b03fed530d231380a5793`,
réseau coupé, racine et SDK en lecture seule : getconf donne glibc2.36.
Le premier contre-témoin n'a pas chargé de moteur : Python absent, rc127,
donc NON QUALIFIÉ. Le second, `ld-linux --list`, signale les versions absentes
MAIS rend rc0 : lui aussi NON QUALIFIÉ comme oracle d'exécution. Ses sorties
et les diagnostics restent conservés ; aucun rouge converti en vert.
**Ne jamais prendre ldd/ld-linux --list ou son seul rc comme preuve de chargement.**
Le juge est le programme réellement exécuté, ses requêtes, sa réouverture et
ses mappings. Un SDK pour un runtime plus ancien demanderait un autre bâti
sur ce runtime, un digest et une qualification séparés, sans remplacer celui-ci.

## CI privée : état et consommation préparée

Les workflows lus à aa12/ca4b testent le client sans téléchargement de SDK.
Le run privé nect4r46986455794 prouve Ubuntu26.04.1/image
`ubuntu26/20261129.15` (version20261129.15.1). Le document de cette image donne
g++15.2 ; la sonde G a été bâtie avec GCC16.2.1. Le SDK n'a PAS été testé dans
ce runner et `ubuntu-latest` n'est pas un pin de plateforme stable.

Après choix de distribution par Lucie : fixer `ubuntu-26.04`, ou une image par
digest qualifiée, télécharger un asset à URL/version fixe, vérifier archive et
manifeste, construire/exécuter load.cpp AVANT Cargo, puis tester native-store
et native-store+console avec les bases privées d'Embar. Le cache Cargo natif
doit inclure digestSDK, plateforme, toolchain, lock et pin du pont ; ne pas
restaurer un ancien target comme preuve d'identité. Le flag shared empêche un
bâti CMake statique implicite si le SDK est correctement fourni.

Fragment de job inactif, à adapter dans le dépôt privé par son propriétaire :

```bash
# ENGINE_TOOLS est un checkout du commit9550c418f7... ci-dessus.
# SDK est un dossier NEUF extrait de l'archive après contrôle de son SHA256.
python3 "$ENGINE_TOOLS/sdk_ci.py" verify "$SDK" \
  --manifest-sha256 215f8fd4845a7f9dee7cab03aa7ea0522d7984b567e50a23435579730ea44872
# Pour RUNPATH relatif, placer SDK sous "$BUNDLE/sdk" et load sous "$BUNDLE/load".
g++-15 -std=c++20 -O1 -I "$SDK" "$ENGINE_TOOLS/load.cpp" \
  -L "$SDK" -lrag3db '-Wl,-rpath,$ORIGIN/sdk' -o "$BUNDLE/load"
PROBE=$(mktemp -d "$RUNNER_TEMP/sdk-probe.XXXXXX")
"$BUNDLE/load" "$SDK" "$PROBE/new.rag3db"
# Les variables restent locales au job, pas de ldconfig ni d'installation.
export RAG3DB_SHARED=1 RAG3DB_LIBRARY_DIR="$SDK" RAG3DB_INCLUDE_DIR="$SDK"
export LD_LIBRARY_PATH="$SDK"
cargo test --locked --features native-store
cargo test --locked --features native-store,console
```

## Gestes réservés à Lucie

Le livrable à approuver est l'archive privée et ses SHA256 ci-dessus.
La publication (asset de release/artefact) et l'activation du job ne sont pas faites.
Deux distributions à choisir : asset public immuable du dépôt moteur public
(lecture sans nouveau secret dans la CI privée), ou asset privé/cross-repository
(droits et token de lecture à établir par Lucie). Aucun token n'a été lu/créé.
Ne pas promettre que le GITHUB_TOKEN de nect4r lit les artefacts d'un autre
dépôt privé. Une fois la distribution autorisée, la CI réelle devra encore
prouver son chargement et le backend natif d'Embar avant de dire « CI verte ».
