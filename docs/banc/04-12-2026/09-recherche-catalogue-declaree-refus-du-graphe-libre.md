# Recherche catalogue déclarée ; appel refusé par la politique de graphe libre

## Reprendre et résultat

PC `/home/lucied/git_workspaces/banc/04-12-2026-catalogue-search`, branche
`codex/banc-catalogue-search-04dec`, source exécutée `fcd69a7bfd`.
Témoin `concession_vertex_tests::catalogue_search::a_scripted_catalogue_exposes_search_then_receives_an_unchanged_new_query` :
**0/1/0, 10,06 s, rc101**. Arrêt au premier rouge ; aucun rejeu après diagnostic.

Les derniers reçus relus, `banc-concession-customer-probes-20261203-1801`,
qualifiaient filtre/fiche mais aucune recherche naturelle. Leur verdict n'a pas
été modifié, et ces sondes n'ont pas été rejouées isolément.

Cette suite prolonge le scénario complet TTY existant, sans fixture/runner métier
supplémentaire : vraies lectures, création backend, délégation/construction,
filtre erroné et correction, fiches et clôture ; puis le double lit le manifeste,
y rattache `search_vo` au gabarit commun `builtin:tools/search_structured.mmd`
pour `Vehicule`, options BM25, et relit les octets. Pas de modification produit.
Déclaration/rechargement réussis, commit produit du backend
`997a50eb14ecc32b6a90ad02c0714ec5ab51fa53`.

Le juge envoie ensuite, après arrêt de la boucle, **exactement** :
« Je cherche une 430d xDrive Coupe ».
Un appel natif `run_graph(graph="search_vo", arguments={query: ...}, dry_run=false)`
est conservé, backend réel créé `2f271e33149e`. Aucun filtre n'est dérivé du texte.
La réponse refuse `SearchSourceNode`, `error=forbidden_node_type` ligne17.

## Borne réellement atteinte

Le juge existant reste **NONQUALIFIÉ**, avec filtre, fiche connue, fiche inconnue
et identité backend verts ; recherche indisponible à cette sonde, pas un classement
métier faux. Aucun hit et aucune fiche issue d'une recherche. Aucun signal exécuté :
**BM25 plein texte est demandé/déclaré, pas qualifié** ; ni recherche dense,
hybride ou interprétation sémantique revendiquée.

Recoupement indépendant conservé pour la fiche VO-00072 : neuf champs/prix
concordent avec `annonces.csv`, source juge hors portée de l'agent. Le vrai reçu
`document_range` situe l'annonce à la ligne API7, Prix `7 500 HT`, C4 (110ch),
Caen ; la fiche donne 9000 TTC/GAZOLE. Aucun nouveau lecteur ni filtre rejoué.

Cas discriminant prévu, non atteint : VO-00001 `430d xDrive Coupe` est hybride
GAZ+ELEC HNR, distinct de la 420d et absent du filtre diesel. La ligne API11 du
même vrai reçu documentaire porte BMW, Hybride et `11 300 €`. Attendu et référence
restent juge-only ; ils ne sont pas fournis au double. Aucun résultat de recherche
ne lui est attribué puisqu'il n'y en a pas.

## Diagnostic et prochain raccord

Source `backend.rs` : le nom `run_graph` passe par `run_graph_dry`, qui joue aussi
un graphe nommé **sous les bornes du graphe libre**. Le refus est donc cohérent :
la politique donnees n'autorise pas les nœuds de recherche. Déclarer le graphe
ne rend pas cette voie exempte de politique. Aucun type ajouté à l'allowlist.

Dans le catalogue effectivement reçu après déclaration, `search_vo` n'apparaît
pas ; `run_graph` reste offert avec le backend créé. La façade actuelle
`created_backend_tools.rs::ON_A_CREATED_BACKEND` route neuf outils communs, pas
les noms d'outils déclarés arbitraires. Aucun appel direct hors catalogue ou
contournement de droits tenté. Cette preuve ne démontre pas que toute recherche
produit est impossible : elle borne cette composition et son chemin d'appel.

Prochain raccord à arbitrer par C7 avec **ED (façade/outils créés) et Archi
(contrat appel d'outil déclaré versus graphe libre)**, Banc garde le témoin :
rendre l'outil livré atteignable sous l'autorité de la tâche, ou identifier la
voie autorisée existante. Ne pas élargir silencieusement les nœuds autorisés ni
appeler directement le backend pour escamoter le refus observé.

## Appels et limites du témoin

25 appels racine conservés : 19 outils du parcours existant, trois appels utiles
ajoutés (lire manifeste, déclarer, relire), trois `step_done` dont deux répétitions.
Le wrapper scripté répète son arrêt ; la boîte finit par `ended`, texte « l'agent
n'a pas répondu », coût/calls0. Cette limite du double est conservée et distincte
du refus de recherche. Le supplément utile est **trois appels agent + une sonde
juge** ; aucune sonde fiche naturelle après le refus. Les anciens résultats du
helper sont réutilisés pour filtre/fiches et rapprochés aux vrais call_id du fil.

Aucune preuve frontend/IDE filmée ni navigateur visiteur neuf dans ce témoin
**API native**. Pas d'URL publique, jeton visiteur ou déploiement. Aucun fournisseur,
paiement, hausse de plafond, suppression de marqueur ou dépôt en file. Les deux
essais réels, leurs films, le rouge du rapport07 et le rapprochement08 sont intacts.

## Preuves

`/home/lucied/.cache/rag3weaver-build/banc-catalogue-search-20261204` :
`verdict.json`, `business-verdict.json`, `independent-search-probe.json`,
`customer-proof.json`, `stock-card-crosscheck.json`, `search-extension.json`,
`scripted-actual-evidence.json`, `live-backend-identities.json`, recettes/log,
validation et manifeste à allowlist explicite (pas de HOME/TMP privé).
