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
  branche emb-sonde-bases-tenant, source publiée27929ef061.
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
