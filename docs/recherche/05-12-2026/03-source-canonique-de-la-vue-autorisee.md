# Vue autorisée de B : association à la source non transportée

## Verdict en lecture seule

**Bloquant : l'attribution de vues à la tâche ne transporte pas la paire
(source canonique, référence de couche).** Recoupement de la source Archi
`ccc77fc01f20fb357c217bbc4837a0e9cd847b63`, documentation
`5f7a8227c02d276d2aa9de07cec2bb0452f3ed74`, rapport Archi20. Aucun nouveau
run ni modification runtime. Le premier rouge natif Archi 0/1/0, 5,24 s
reste la preuve d'exécution ; il n'est pas rejoué ni présenté comme exécuté
par Recherche. L'observation JSON a été relue directement sur PC.

La vue de A est bien portée par un reçu contenant ensemble `manifest` et
`layer`. Il ne manque donc pas toute information dans l'hôte. Ce qui manque
est la liaison accessible depuis le droit effectif attribué à B, sans scanner
les autres sessions ou les backends et sans déduire une source d'un nom.

## Chaîne existante, exactement

Sur le pin source ci-dessus :

- `daemon_host.rs:1353` compose le reçu d'ouverture avec manifest, path,
  branche, fork ; la couche est ajoutée si enregistrée. `noter_l_ouverture`
  l'enregistre dans le fichier de la session A, via `fichier_de_vue`.
- `Tache` (`daemon_host/taches.rs:25` et suivants) porte son propre manifeste,
  son parent_manifest, son projet, parent_session, vues et vue_active.
  Les trois derniers champs ne contiennent pas le manifeste source par vue.
- `donner_les_vues` (1416) affecte session, `Vec<String>` et active ;
  `changer_les_vues` (1434) conserve cette représentation. Aucune validation
  d'existence contre un dépôt source ni transport de cette source dans ce chemin.
- Dans le témoin, parent_session de B est sb, distincte de sa. Le contrôle hôte
  concluant reçoit séparément le manifeste A comme argument privilégié ; il
  n'établit pas que B dispose de cette liaison dans son contexte.
- `vues_ouvertes_de` (`daemon_host.rs:1864`) lit la session nommée et projette
  seulement `(nom,couche)`. La session B ne possède pas le reçu d'ouverture A.
  Lire tous les fichiers de sessions pour le retrouver serait un inventaire
  global, exclu de ce lot.
- `native_views.rs:17-33` relit tâche/session/ensemble puis `b.view_names()` :
  b est le backend de tâche atelier, pas le dépôt de A. La projection de noms
  du backend B et son intersection avec les chaînes autorisées ne peuvent
  inventer la liaison manquante.
- `projects.rs` associe un projet à des collections repos/backends. Ce n'est
  pas une association univoque par référence de vue. Prendre le premier,
  essayer tous les backends, ou utiliser le seul backend de cette fixture
  n'établirait pas le contrat général. `parent_manifest` désigne le parent
  atelier dans ce parcours, pas le dépôt partagé A.
- `ViewFollower` garde signal/thread/compteurs, pas une table source/couche
  exploitable. Le chemin embarqué dans `worktree:` ne prouve pas quel catalogue
  possède la couche et ne doit pas servir de déduction d'identité de source.

## Observation conservée et limites

Le reçu relu dans les preuves Archi dit : A_ready=true, B_scope contient
backend et layer A, contrôle hôte sur manifeste A concluant, vrai retour B
`views:[{name:"backend"}]`, active backend/task. Les droits ne sont pas perdus
par cette seule observation ; la résolution du catalogue source manque.
Aucun contournement par recherche de contenu, Git ou ouverture supplémentaire.
Aucune nouvelle preuve d'autorisation, réutilisation, lecture ou filtre diff.

Fermetures FTS/Drop et relance sur manifeste temporaire disparu restent les
signaux secondaires du run Archi, conservés dans closing-errors.log. Aucun
correctif, suppression, quiescence instrumentée ou causalité fine ajouté ici.

## Propriétaires et premier contrôle utile

Recherche porte l'identité de vue et sa source ; Archi porte la façade et
l'attribution/persistance des vues de tâche. Le point à convenir avec C7/Archi
est le transport d'une référence qualifiée par sa source, depuis une
association vérifiée lors de l'attribution. Le reçu existant de A est un
producteur candidat ; ce rapport ne crée ni registre global ni nouveau droit.
Les anciens ensembles de chaînes ne doivent pas recevoir une source devinée.
Conserver `backend` comme référence locale, sélection et droit séparés.

Premier invariant à fournir avant une nouvelle passe : pour layer A autorisée
à B, une association canonique vérifiée au manifeste/catalogue A, disponible
à l'appel et distincte d'une donnée libre du prompt. Refuser ambiguïté/source
absente ; ne pas rendre une vue étrangère. Ensuite seulement réemployer le
même témoin Archi, avec appel réel B et références autorisées. Recherche de
contenu et restriction aux lignes modifiées restent des verdicts distincts.
Aucun changement de ce contrat ni de l'oracle n'est implémenté dans cette RO.

## Reprendre / pins PC

Worktree Recherche réutilisé :
`/home/lucied/git_workspaces/recherche/05-12-2026-pr-view-sharing`.
Branche personnelle `codex/recherche-view-source-05dec` depuis docs5f7a.
Ancienne branche `codex/recherche-pr-view-sharing-05dec` conservée à a2b118.
Archi WT relu propre au pin5f7a avant étude ; aucun de ses fichiers édité.
Fichiers à coordonner : `daemon_host/taches.rs` (attribution/vue persistée),
`daemon_host.rs` (reçu/ouvertures), `daemon_host/native_views.rs` (résolution
façade). Aucun verrou produit pris, aucun diff produit actif.

Preuves PC existantes inchangées :
`/home/lucied/.cache/rag3weaver-build/archi-native-views-20261205`.
Manifest annoncé par Archi `04adfa26efba90e119182fb202c8ec9802af8769e6ed3c65dad3563e1e9864cf` ;
observation relue, pas de réhash complet revendiqué ici. Anciennes preuves
Recherche `pr-view-sharing-20261205-15` conservées. Aucun test/build, fournisseur,
GitHub, Sairen, contenu professionnel, file ou déploiement sur cette reprise.
