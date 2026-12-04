# Invocation créée : recherche BM25 exécutée, double arrêté sur le retour rendu

## Résultat et reprise

Worktree PC `/home/lucied/git_workspaces/banc/04-12-2026-catalogue-invocation`,
branche `codex/banc-catalogue-invocation-04dec`. Source exécutée
`9e19a3336eb6f5dc08a2489ce96bc9acbc1bb1b6` : **0/1/0, 21,27 s, rc101**.
Arrêt au premier rouge fonctionnel, aucun rejeu après ce constat.

**Le raccord ED fonctionne dans cette composition : opération offerte, appel
réel routé et recherche BM25 exécutée. Le parcours annonce → fiche n'est pas
qualifié : le double attendait un résultat JSON alors que l'outil rend du Markdown.**
Ce n'est ni une recherche vide ni une interdiction du nouveau raccord.

Le juge filtre/fiche existant, appliqué sans rejouer leurs appels aux reçus de
ce même parcours, garde ses quatre contrôles verts (filtre, connue, inconnue,
même backend). Son verdict catalogue global reste NONQUALIFIÉ : aucune fiche
issue de la recherche nouvelle n'a été ouverte. Les observations enfant restent
séparées de la preuve d'équipier persistant rouge ; aucun verdict de ce dernier
n'est changé.

## Composition vérifiée

Pin ED distant `a7975e784db7b3d93fc1d229d3e762ae08255859` recoupé.
Delta requis depuis `9050af69c0` repris sur cinq fichiers seulement : classifier
backend, format de réponse, façade des backends créés, boîte du pas et témoin ED.
La fusion générale d'amont a été examinée puis abandonnée avant commit ; elle
composait des chantiers non requis. Application à trois voies, unique conflit sur
la liste des modules de tests : conserver les deux modules. Composition `76b8743cb6`.

Implémentation de `run_graph_dry` et toute la fin de backend.rs identiques à la
base Banc, SHA conservé dans `composition.json`. Aucune permission de graphe
libre ajoutée, aucune identité modèle ni garde Banc supprimée. Les 33 tests/F9
ED sont des preuves de sa source ; pas un vert global transféré à cette union.

Premier lancement `c9e71f022e` : refus **de compilation** E0283 sur le `.into()`
d'un nom de tool de MockLlm ; aucun test/parcours démarré. Correction du seul
typage, source `9e19a3336e`, puis le contrôle natif unique ci-dessus. Refus initial
conservé séparément, aucune modification produit pour ce typage.

## Contrat et appels réellement joués

Même scénario complet TTY que rapport09, doubles locaux, création réelle
`atelier-vo`, manifeste modifié puis relu. Le catalogue réellement offert contient
`invoke_created_tool` avec les variantes autorisées `atelier-vo/search_vo` et
`atelier-vo/fiche_vo` ; leurs schémas sont conservés dans `search-extension.json`.

Le double transmet exactement la requête visiteur neuve :
**« Je cherche une 430d xDrive Coupe »**.
Appel réel `catalogue-search-3`, `invoke_created_tool` :
backend `atelier-vo`, operation `search_vo`, arguments contenant seulement `query`.
Aucun filtre calculé depuis la requête. La réponse `render.meta.query` est égale
au texte envoyé. Cible attestée `266b2e62db40`, label atelier-vo ;
parent `agent-1a23f77db8a-1`, run `graph-1a23f7822c2-57`.
Ces identités sont des métadonnées produit du vrai tour d'outil, pas une cible
reconstituée par le juge ni un appel direct Backend.call.

Type réellement observé : **recherche lexicale BM25**, sur les enregistrements
Vehicule. bm25Count=2, vectorCount=0, sparseCount=0, rerankedCount=0,
pendingCount=0, partial=false, consistency=eventual. Pas de dense/hybride ni de
compréhension sémantique ou de traduction automatique d'intention démontrée.
Le moteur avertit de son traitement des séparateurs, du mot court « Je » et d'une
similarité lexicale maximale 0,59 sous son seuil 0,88. Ces avertissements restent
dans le reçu ; aucun seuil modifié ni score élevé prétendu.

Retour affiché :

1. `430d xDrive Coupe`, score 7,44, bm25 ;
2. `420d xDrive Gran Coupe`, score 4,18, bm25.

Recoupement hors agent avec le CSV de référence et le vrai `document_range` du
même parcours : versions uniques VO-00001 et VO-00022, hybrides GAZ+ELEC HNR,
donc distinctes du filtre diesel déjà vert. La première source est ligne API11,
BMW, Hybride, `11 300 €`. **Ce sont des identifications documentaires du juge** :
la réponse affichée contient version/extrait et identifiants courts, pas la
référence VO complète. Aucun attendu ou référence fourni au double pour ouvrir
artificiellement une fiche.

## Premier maillon manquant

Le callback fait `serde_json::from_str` sur le corps reçu, puis cherche `result`
et `ref`. Le vrai corps est `# Search: ...` en Markdown avec métadonnées finales.
Le parse échoue ; l'observation scriptée `search_response=null` ne signifie donc
pas que le produit a renvoyé null. La version et les deux résultats sont bien
dans le tour persisté. `card_operation_offered=true`, mais aucun appel fiche
naturelle n'est émis. Le message générique du double « résultat non ouvrable ou
contrat absent » est précisé : contrat présent, lecture du rendu non gérée.

Propriétaire de cette suite : **Banc, harnais de lecture du résultat rendu**.
Avant nouveau contrôle, l'adapter au contrat réellement visible et à un critère
issu du résultat, sans injecter de référence oracle ni imposer du JSON au produit.
Ne pas appeler directement le backend ni retoucher run_graph pour cacher ce refus.
Aucun défaut d'exécution ED démontré par ce rouge. Le double répète ensuite son
step_done de refus ; ce défaut de terminaison scriptée reste également visible.

26 appels racine conservés, dont une seule invocation créée ; le supplément utile
à l'ancien scénario est lire/déclarer/relire + rechercher, soit **4 appels utiles**.
La fiche naturelle est non atteinte. Pas de sonde native directe ni d'appel juge
supplémentaire ; les contrôles filtre/fiches sont réutilisés depuis les reçus.

## Preuves et limites

Racine PC :
`/home/lucied/.cache/rag3weaver-build/banc-catalogue-invocation-native-20261204`.
`verdict.json` conserve appel/réponse réelle, métadonnées, rangs et recoupements ;
`scripted-actual-evidence.json`, `search-extension.json`, `filter-card-proof.json`,
`filter-card-verdict.json`, `composition.json`, logs/recettes/validation et manifeste.
Les 17 fichiers du manifeste du rouge rapport09 sont revérifiés sans changement.
Le refus de compilation est sous `banc-catalogue-invocation-20261204`, indexé aussi.

Témoin d'API **de la tâche**, pas de frontend IDE ni de navigateur visiteur neuf,
aucune URL publique, pose ou déploiement. Zéro fournisseur payé, hausse de plafond,
dépôt ou nouvel essai DeepSeek. Les films, les deux essais réels, la persistance
scriptée et ses trois inédits restent inchangés.
