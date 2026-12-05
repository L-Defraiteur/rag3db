# Source de vue attribuée : code compilé, premier appel B bloqué par un tour actif

## Pins et résultat

Branche `codex/recherche-view-source-05dec`, même worktree PC
`/home/lucied/git_workspaces/recherche/05-12-2026-pr-view-sharing`.
Réservation des trois blocs confirmée par C7 après recoupement auprès d'Archi.
Témoin prépublié `74aaa5f6a6`, produit exact exécuté
`2f2c9c698b5d03bea1e5ff4f59d4247fbfedd39c`. Pas d'autre composition que la
base Archi5f7a/ccc déjà nommée au rapport03 et la préparation9826.

Compilation réussie. Une invocation exacte du témoin historique renforcé,
sous poste CPU/32G/j8, borne900s : **0/1/0, 5,15 s**, rc101.
**Bloquant qualification** : premier `chat_turn` explicite de B retourne
`un tour est déjà en cours sur ce backend (run agent-1a2457f2462-7)`.
Aucun appel `views` observé dans cette passe, observations modèle=[] ;
le refus arrive avant le juge de contenu du catalogue et avant le discriminant.
Aucune relance de qualification après ce rouge.

## Raccord implémenté et frontière

`Tache.sources_de_vues` est une map optionnelle par défaut, couche exacte vers
manifeste canonique. Les anciens registres sans ce champ se désérialisent
sans migration ni source devinée. Les suppressions de vues élaguent seulement
leurs associations ; la duplication et la carte de fermeture/réouverture
transportent les associations conservées, à revalider à l'appel. Ces parcours
n'ont pas reçu de tests supplémentaires dans cette qualification bornée.

`attribuer_source_de_vue` est une opération hôte Rust, pas un outil offert
au modèle ni une nouvelle route. Elle relit le reçu exact nommé dans la
session propriétaire vérifiée, via `source_de_vue_ouverte`, sans scanner les
autres sessions. Ce reçu doit fournir couche et manifeste. La couche doit
DÉJÀ appartenir à l'ensemble de la tâche destinataire ; le catalogue source
déjà hébergé et ouvert doit la contenir. Une association différente existante
est refusée comme ambiguë. La tâche est relue avant conservation, sans changer
ses vues ni active. Aucun droit ni backend n'est créé/ouvert par ce raccord.

La façade native relit à l'appel les sources de la tâche, vérifie la même
identité canonique et la couche via `view_names` du backend source déjà ouvert.
Le slot source est emprunté en lecture, sans `with_backend` qui pourrait
réouvrir un backend. Pour une vue sans association, une vue réellement locale
continue de se résoudre sur le backend courant ; une vue étrangère sans
source vérifiée provoque un refus explicite. Aucun projet arbitraire, nom
libre de modèle ou inventaire global ne sert de repli.

Cette API hôte doit être appelée par le propriétaire lors d'une attribution
qualifiée ; le témoin le fait explicitement avec le reçu A. Les anciens
callers de `donner_les_vues` ne sont pas transformés silencieusement en
attributions qualifiées. Le raccord de tous les callers/interfaces n'est pas
revendiqué. Découverte ne vaut ni sélection, ni accès au contenu, ni masque.

## Premier rouge et diagnostic

La préparation A, son HEAD synthétique, son attente d'écriture et l'attribution
qualifiée de source ont passé avant le refus de tour. Le contrôle hôte B sur
le manifeste A liste toujours sa couche ; Git worktrees avant/après identiques.
Ces succès intermédiaires ne qualifient pas un appel natif ni une réutilisation.

Le montage décide deux cartes de lecture avec `backend=Some(B)`. Le code
`atelier_fichiers.rs:335` appelle `relancer_apres_la_carte`; vers370 un thread
appelle réellement `chat_turn`, puis attend/recommence si un tour est actif.
Le run concurrent est observé mais son identité n'est pas corrélée à une carte
précise par cette preuve. La collision avec ces relances est l'explication
appuyée par ce chemin, pas un défaut de résolution source démontré.
Première action utile : synchroniser la fin des tours de préparation réels
avant d'activer la capture B et lancer son tour explicite, sans désactiver le
produit ni injecter le catalogue dans le prompt. Aucun tel correctif appliqué.

Le discriminant prévu retire uniquement le nouveau champ d'une attribution
sérialisée pour simuler l'ancien registre, puis appelle réellement B et exige
un refus de source. Il n'a PAS été atteint. Relecture supplémentaire du
harnais : son extraction par premier résultat `views` parcourt l'historique
entier du second tour ; elle devra être corrélée au nouvel appel pour ne pas
confondre l'ancien succès avec le nouveau refus. C'est une réserve de harnais
**bloquante pour sa future qualification**, non un résultat exécuté ou corrigé.

## Conservation / suite à relayer

PC : `/home/lucied/.cache/rag3weaver-build/recherche/view-source-20261205-16`.
16 fichiers, 406097481 octets ; manifeste SHA256
`d17cf96962ba35e6ae2fec485248efe67e36ea4f8c4655214ea1c27167622cfb`.
Bruts `observed.json`, `test.log`, compilation/source/ELF copiés et hachés.
`closing-errors.log` extrait sans remplacer le brut : quatre fermetures FTS
incomplètes, Drop et relance sur manifeste temporaire disparu après panic.
Aucune fermeture propre ni quiescence instrumentée du moteur revendiquée.
Processus de qualification terminé ; aucun second lancement ni correction.
Anciens rouges Recherche15 et Archi conservés sans modification.

Pour C7/Archi : code disponible au pin2f2, résultat de découverte NON acquis,
réservation à ne pas considérer comme un vert ou une livraison. Recherche
reste propriétaire jusqu'au verdict après correction autorisée du harnais.
Pas de fournisseur, service partagé, Sairen, déploiement, file ou F9.
Lecture/réutilisation de la vue et restriction aux lignes diff NON JOUÉES.
