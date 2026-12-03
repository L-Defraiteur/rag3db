# Correctif search_in_files et qualification du lot1

Ticket : docs/codeparsers/tickets/2026-12-02-terminer-search-in-files-hybride.md.
Deux rouges4542cd0be0 confirmés par journaux et rc101 : délai lexical tenu par
le fournisseur synchrone et cache confondant deux durées de vie à même adresse.

## Correctif

Un modèle possédé Arc pendant le travail, identité monotone attribuée sous
registre Weak, cache par identité et contenu. La réservation Weak empêche le
remplacement du modèle enregistré à même adresse ; les poids ne restent pas
vivants par le cache. Changer de modèle demande une nouvelle instance.
Un appel en vol par modèle, huit globalement ; attente par échéance monotone,
lexical rendu si le creux tarde/échoue. Les travaux encore suspendus gardent leur
place jusqu'au retour réel ; pas de prétention à tuer un callback arbitraire.
Résultats tardifs réutilisables, cache borné, erreurs fournisseur dites.

Sur e681508c1a :8PASS des témoins ciblés dont les deux invariants ; seul rouge
attendu : outil absent du manifeste. Archive luciepc :
~/.cache/rag3weaver-build/archives/codeparsers-search-in-files-core-fix-20261202/.
Sur6b1bb66184, garde des trois catalogues :3FAIL absences ; après520c91a5e2,
3PASS. Code workspace/snapshot et relais atelier déclarent l'outil ; test Rust
charge le vrai manifeste code copié, sans réinventer sa déclaration d'outil.
Un témoin supplémentaire75486156bc éprouve appel unique et reprise tardive.

## Qualification à réaliser sur la tête exacte de ce document

Worktree d'édition tablette et worktree de validation luciepc inchangés depuis
rapport02. Seul target luciepc target-codeparsers-search-in-files. Poste CPU,
timeout,32G et8jobs ; lib2589c50f6b épinglée. Jouer filtre search_in_files,
graph_tool, node_factories puis check_features ; arrêter au rouge inattendu,
conserver les journaux et diagnostiquer avant nouvelle exécution. Aucun verdict
futur n'est déclaré ici. Le pousseur fait la passe complète après dépôt.
Les attestations8a41523818 ne sont pas réutilisées sur cette tête.

## Lot2

Bloqué par witness-hosts-close-2 (archi) puis tool-output-handles-2. Confirmation
explicite archi reçue : pas encore déposé/atterri, qualification cfg et navigateur
en cours. Ticket archi et chaîne de dépendances dans le ticket de reprise.
Préserver les branches/lots existants ; ne pas réimplémenter OutputKeep.
Après atterrissage effectif, lot2 sur nouvelle branche/worktree : recherche sur
poignée output: sous son scope, option search de ToolOutputLimit, témoins rouges
puis verts et nouveau dépôt avec parent exact si empilage nécessaire.
