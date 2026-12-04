# Prix décimal qualifié ; mutation de contrôle refusée

Même branche/worktree visiteur BancPC, source **d5c73ab2e2**. Rouge natif26,
son film et ses reçus restent inchangés. Un seul nouveau parcours local après
le contrôle du comparateur ; aucun paiement, déploiement ou mise en file.

## Comparaison isolée : rouge puis vert

Rouge2002d1909f :0/1/0,0,00s,validation-2uq6f50q : Value11300≠11300.0.
Correctifd5c73 : **1/0/0,0,04s**,validation-4q2yp7amVERT. Trois équivalences
numériques (11300/11300.0,10/1e1,zéro/-0.0), dix négatifs (prixdifférents,
null facezéro/null,texte faceprix/zéro,booléens,signe,grandentier distinct,
0.1+0.2 face0.3) et vrai reçu historique comparés.

La clé canonique signe/coefficient décimal/exposant vient du Number JSON sérialisé ;
aucune epsilon, mise à l'échelle centimes, arrondi ou coercition des types.
Zéro numérique garde sa valeur ; absence/null ne deviennent jamais zéro.
La fonction ne récupère pas une précision déjà perdue en amont dans un f64.
Deux assertions du harnais utilisent ce comparateur, aucun prix agent changé.

## Nouveau parcours : premier rouge distinct

Native **0/1/0,63,72s**,validation-wo3yl08fROUGE. Backend créé
**atelier-vo/102f371c40e8**, livraison par agents scriptés et jugeAPI6verts.
Navigateur recherche→filtre→fiche atteint ; VO-00001,11300€, contrôle numérique
passe et prix relu contre le CSV indépendant (pas de données attendues injectées).

Premier échec ensuite : le petit graphe de mutation **du harnais**, pas de l'agent,
porte `%% param: rows list!` sans description ` -- `. Réponse réelle run_graph :
`Ok({"error":"spec","valid":false,"detail":"… séparateur ' -- ' manquant"})`.
Ce Ok est celui du transport Rust, PAS une mutation réussie. Aucun changement de
stock par ce graphe invalide n'est établi/exécuté. Le harnais n'a pas contrôlé ce
verdict sémantique avant de cliquer Recharger et d'attendre12345.

Le clic et une seconde requête de fiche200 sont visibles dans le diagnostic
du timeout ; la vue reste11300, ce qui ne prouve aucun cache ou défaut backend.
Après20s inchangées d'attente, assertion navigateur échoue. Aucun raw final
visitor-after-reload.json sauvegardé avant panique : limite de collecte explicite.
Aucun correctif/rejeu après ce nouveau rouge.

## Film et fermeture conservés

Film visitor-film/2026-12-04-125417-Local_visitor_search_filter_card_from_agent_declarations-d5c73ab2e2.webm :
**1920×1080,25fps,15,32s**, image exportée finale inspectée native : référence et
prix11300 inchangé lisibles. Sa durée exportée n'est pas la durée63,72s du test
ni une preuve de tout le temps d'attente. La fiche reste du JSON brut.

visitor-stop-http.json :200/texte«arrêt». visitor-closure.json : during_panictrue,
joinOk,shutdownuniqueOk,mêmeinstance sans réouverture. Portlocal38845 fermé
après test ; aucun serveur laissé actif. Zéro token admin fourni ou publication.

## Prochaine frontière et pièces

Banc : corriger la fiche de paramètre du graphe neutre de mutation suivant le
contrat existant, puis vérifier valid/erreur/résultat avant d'attendre un nouveau
prix. Pas de modification de droits, de graphe métier agent, de prix attendu
pour faire passer le test. Le prix rechargé reste **NONQUALIFIÉ**.

PC `~/.cache/rag3weaver-build/banc-visitor-price-{red,green,reload}-20261204` :
logs/sources, price-control.json du vert, état et transcript agent, jugeAPI,
visitor-stock-mutation.json, images/film/export-probe, arrêt/fermeture, verdict.json
et proof-sha256.txt. Registre après contrôle SHA identique
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01.
Aucun fournisseur, secret/ADC, paiement, exposition publique, déploiement ou dépôt.
