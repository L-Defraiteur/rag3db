# Attachement concurrent d'une même racine — diagnostic RO unique

Ticket multi-dépôts existant, suite du rapport Archi19 cafda75d56. Lecture
sur luciepc uniquement, source témoin exacte
`9862db9571b5ebba80e7b2ba1fffb1b9886bb890`. Aucun nouveau témoin, index,
correctif, suppression, accès métier ou Sairen. Archi garde le témoin natif.
Pas de diagnostic concurrent trouvé dans l'historique consulté ; un seul
suivi Recherche, sur recherche/attached-repository-routing-04dec-r1.

## Observé et provenance

Archi rapporte0/1/0,7.57s,rc101, validation-lgn8wxax ROUGE. Recherche a relu
personnellement evidence-7b1f.json (327903B,SHA256
`b78e1e31778f6725ac18e0df6a05bc64e62f58c0f5ad867e89dd67e17675250e`)
et summary.json (4220B,SHA256
`08c54b2bf560fe1165a016934b6736186259d2ad4f58c1c5a9b4a130cdd5d4cd`).
Pas de réempreinte prétendue de toute la validation native d'Archi.

Stage sauvegardé : two_ordinary_clients_finished. ordinary-a rc1, refus
« code-multi-root existe déjà » ; ordinary-b rc0, une seule tâche, projet
choisi null ; trois générations Callback locales dans l'exercice propriétaire.
Le rc0 ne signifie pas succès métier : arrêt sans progrès rapporté par Archi.
Aucun de ces appels n'est un nouveau run de Recherche.

Le source du harnais construit UNE racine puis la canonicalise ; les deux
processus utilisent ce même current_dir, même daemon.json, même serveur
4threads et mêmes racines config/data. Deux projets déclarés peuvent contenir
cette même racine : cela ne crée pas deux racines différentes. Le refus
précède les juges de choix projet/pairs/boîte/livraison, non atteints.

## Chemin appelant au pin9862, pas au pin Recherche

1. tty/src/main.rs247–261 : dossier courant → folder_repository ; première
   résolution échoue, puis fallback open_folder.
2. tty/src/client.rs50–62 : POST/session, puis POST/dossiers/ouvrir avec la
   session ; ce ne sont pas deux hôtes indépendants.
3. daemon_host.rs3895 puis1658/1780 : ouvrir_un_dossier appelle
   HoteDesWorktrees::attach_with(&lettre,false). La racine synthétique est
   non Git et non vide ; elle s'ouvre sans index, pas un lancement FTS en
   concurrence. Une éventuelle pose de l'atelier est en amont du refus ciblé.
4. worktrees.rs696–724 : canonicalisation → name_of_tree → manifest →
   `deja=manifest.exists()`707 ; si faux, add_files712 ; hosted/with_backend
   viennent ensuite. Le verrou de slot backend ne protège donc pas cette
   phase d'inscription antérieure.
5. code_tree.rs237–304 : add_files_with refuse si dossier.exists253,
   crée le dossier265, copie templates266, pose name/database/root dans le
   JSON, écrit le manifeste299, puis marque/déclare le dossier304.

Le gabarit temporaire a son suffixe PID+compteur atomique : le refus observé
nomme l'inscription code-multi-root, pas ce dossier temporaire de gabarit.

**Fait de dépendance vérifié :** ni b5b19ed340 ni d433b7aa9c n'est ancêtre de
9862db9571. manifest_for_tree/with_tree_registration sont absents de ces
fichiers au pin du témoin. Il ne faut donc pas attribuer ce rouge au nouveau
chemin Recherche ou prétendre qu'il vient de le qualifier.

## Identité et moment de publication

**Bloquant confirmé sur le chemin du témoin :** admission non sérialisée avec
une décision d'existence devenue périmée. Le source et le message exact
permettent de localiser le refus : cet appel a pris !deja puis trouvé le
dossier déjà présent dans add_files. Le harnais donne une même occurrence
canonique, pas deux dépôts homonymes.

Entrelacement suffisant, sans prétendre une trace syscall : les deux voient
le manifeste absent ; un créateur pose le dossier ; l'autre atteint ensuite
le refus dossier.exists. Lequel a franchi chaque ligne à quelle microseconde
n'est pas journalisé. On ne déduit pas davantage de chronologie de l'ordre
des sorties. La première existence du dossier ne prouve ni manifeste valide
ni fin d'inscription.

Publication en plusieurs étapes au pin9862 :
- dossier réservé265, manifeste éventuellement encore absent ;
- copie266 pouvant rendre visible le manifeste de gabarit avant son adaptation ;
- écriture finale299 avec racine/database de la cible, puis déclarations et
  copie éventuelle des fichiers de base avant retour ; pas de rename atomique
  du manifeste dans ce chemin.

Une autre arrivée pourrait voir un fichier gabarit ou une écriture en cours ;
ce risque source n'est PAS l'échec observé dans cette passe. De même, si les
deux créateurs passaient les contrôles avant mkdir, create_dir_all ne serait
pas une réservation exclusive. Aucun double writer effectif n'est affirmé
à partir des bruts présents.

À distinguer du défaut homonyme historique : /A/server et /B/server ont DEUX
racines différentes mais un même nom proposé. Sur l'ancien code, même une
attache séquentielle pouvait annoncer B déjà attaché en réutilisant A.
Ce défaut exige deux identités. La présente concurrence exige au contraire
UNE identité réutilisée par deux demandes de la MÊME racine.

## Contrôle discriminant proposé, NON exécuté

| Situation | Oracle d'inscription |
| --- | --- |
| Même racine, deux appels séquentiels | Deux acceptations, une inscription/base, même contexte/libellé |
| Même racine, deux arrivées concurrentes | Idem ; le second attend la publication cohérente au lieu de créer un suffixe ou refuser exists |
| Racines distinctes homonymes, même profil | Deux inscriptions/bases et deux références/libellés distincts, aucun droit transféré |

Contrôle de concurrence déterministe à préparer séparément si autorisé :
retenir le premier créateur APRÈS réservation du dossier et AVANT manifeste
final valide, faire arriver le second sur la même racine, puis libérer dans
un délai borné. Conserver avant assertions racines canoniques, profil,
références, transitions de publication et retours. Avec sérialisation, le
second ne doit résoudre/réutiliser qu'après publication ; sur l'ancien
chemin la signature existe-déjà est discriminée de la collision de deux
racines. Barrière/hook de test à convenir, pas une simple attente au hasard,
et ne pas placer une barrière exigeant deux entrants dans le même verrou.
Le contrôle isolé peut rester sur l'inscription/attache sans index ; aucun
remove, changement de basename ou deuxième essai opportuniste pour le passer.

**Non bloquant pour préparer ce contrôle :** la branche Recherche contient
depuis b5b19ed340 le verrou de résolution+allocation+inscription
with_tree_registration (mutex intra-processus et flock config), la résolution
canonique à l'intérieur et une réservation de dossier exclusive. Cela vise
la fenêtre identifiée. **Pas encore qualifié pour deux TTY simultanés :**
les verts f11/d433 sont réattaches/réouvertures séquentielles et projections,
pas une garantie de concurrence ni une preuve que le binaire9862 l'utilise.
Aucun nouveau correctif runtime justifié avant de fixer explicitement la
base du contrôle ; pas d'union effectuée ici. Archi garde son témoin natif.

**Bloquant pour la suite fonctionnelle :** démarrage des deux clients, puis
choix de projet/présence/messages restent à éprouver sur une base cohérente.
Ce refus ne démontre ni absence ni présence des capacités aval.

## État et preuves du diagnostic

Source/publication/retours retenus sur PC :
`/home/lucied/.cache/rag3weaver-build/recherche/multi-root-concurrent-attachment-ro-11`.
Trois fichiers/22182B, manifeste SHA256
`78a905314643e76e30abe2d01949e7343910a74180216bbdb7c25f1f8ed16477`,
réempreinté3/3 : extraits source avec OID, observations limitées et diagnostic.
Originaux Archi inchangés. Aucun build/test/processus de projet lancé,
verrou poste pris, index ouvert/construit, fichier supprimé ou branche changée.
Seuls rapport et ticket Recherche complétés puis poussés ; aucun dépôt/file/F9.
