# Reprise du lot lexical rendu pour conflit documentaire

## Prise et verdict conservé

Lucie autorise la reprise après le verdict officiel2026-12-03T05:29:08 :
emb-lexical-backend-02-12/e9a7e5b2b6 rendu rouge, conflit de repose sur master
b5352c2e50ea7752ed1f968028500274dc45b043 dans le ticket Directory persistant.
Absence du lot dans queue/landed vérifiée avant tout nouveau dépôt.

Les trois lignes du journal officiel (dépôt/prise/rouge) sont gardées dans
~/.cache/rag3weaver-build/emb-lexical-backend-20261203-repose/official-verdict.tsv,
SHA256e9f9d17405b75f19f3cdecd0b2fd751b4fc2a2bc791063d55a37bd639d6f2781.
Le reçu queue-landed-at-reprise.json conserve l'absence. Les versions brutes
du ticket de b5352c2e50 et e9a7e5b2b6 restent dans Git et sont archivées avec
les nouvelles preuves. Ce refus de repose ne vaut pas échec d'un test exécuté.

## Composition et frontière

Branche neuve cx-emb-lexical-backend-20261203-r2 depuis b5352c2e50. Les trois
fichiers backend.rs/backend_optional_embedding_tests.rs/model_source.rs du
correctif ont été appliqués en3voies proprement. Le ticket composé garde comme
préfixe byte-identique tout le corps de master (PR41/46,preuves,SDK et lot5),
puis les informations lexicales de l'ancienne branche et cette reprise. Le
ticket lexical d'origine reste ouvert pour son intégration. Aucun conflit de
code n'est masqué par un remplacement entier par l'ancienne version.

Le rouge logique1b850455d8 et les quatre témoins natifs verts de l'ancien lot
restent des preuves historiques. La nouvelle tête doit être publiée, jouer
les témoins et check_features avec une attestation exacte puis être redéposée
normalement si verte. Ce rapport ne prétend pas ces validations déjà acquises.

## Reprendre

Tablette : ~/git_workspaces/cx-emb-lexical-backend-20261203-r2 ; PC :
~/git_workspaces/embarquement/03-12-2026-lexical-backend-repose ; même branche.
Target de session réutilisé : target-embarquement-sonde, reprise par garde
officielle après fin de ses précédents processus. SDK2589 reste celui imposé
par lib-des-passes, inchangé. Aucun service/GPU/modèle/réservation ni PR41/46
n'est modifié. Le pousseur garde sa passe complète ; l'auteur requalifie ses
témoins, les suites exigées par ses chemins et check_features sur la tête exacte.
