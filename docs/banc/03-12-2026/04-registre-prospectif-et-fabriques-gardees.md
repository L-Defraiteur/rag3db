# Campagne prospective : fabriques gardées et limite qualifiées sur fixture

**Source00dc57172f :25PASS/0FAIL/0ignored,22.25s**, Common validation-yr43au0u VERT/code0/restes[]/nettoyétrue. Les12nouveaux témoins de campagne passent avec les13régressions IDE A17/capture/identités/cumul. Aucun appel Vertex payé, aucune initialisation du registre réel. **Prévol réel encore REFUSÉ**, certificat G UNKNOWN et critères§4 incomplets.

## Origine et autorité

Décision **C7 transmise directement par Lucie** : seule base réelle `/home/lucied/.local/state/rag3weaver/demo-campaign` à luciepc, `Ledger::new(base/usage,base/prices.json)` ; hôtes jetables et fabriques partagent cette destination. Tous appels démo coordonnés par banc sur PC, aucune copie locale concurrente. Le chemin est prospectif, pas un droit de repartir de zéro ; aucun historique modifié.

**G** porte l’inventaire réel des dépenses ET réserves toutes démos/UTC. Note53c27a6111 et certificat2de82cb365, `docs/optimiseur/03-12-2026/demo-budget/opening-inventory.json`, SHA256c6a7f4c13009c9dbad98cb7526e6cac95ac97df394b73bab34b1d9f9665d2887 : UNKNOWN, bornes d’ouvertureNULL, couvertureincomplète, cutoverBLOCKED. Borne d’admission0 n’est pas un solde réel0. Note et complément40b87b48 ont été rattachés au [ticket équipe](../tickets/2026-12-02-deux-agents-terminent-une-petite-tache-dans-l-ide.md) par67ba617ac3/d706637f07, sans dupliquer sa note ni étendre sa fenêtre.

G a confirmé le principe technique proposé par banc : après couverture exhaustive et coupure exclusive attestées, la limite **prospective** du Ledger est `min(10,max(0,10-upperSpent-upperHeld))`. Les réserves pré-coupure restent immobilisées jusqu’à rapprochement explicite, indépendamment de l’âge/PID. Ni soldesNULL ni fichiers vides ne donnent une ouverture0. Ces règles viennent du raccord banc/G ; les valeurs2+1 ci-dessous sont **strictement synthétiques**, pas le résultat de G.

## Raccord implémenté

Fichiers de banc : `src/daemon_host/campaign_registry.rs`, `campaign_registry_tests.rs` et `team_model_factories.rs`, sous les témoins IDE de la crate. Aucun fichier runtime d’Archi ni registre historique modifié.

- Campaign garde un `Arc<Ledger>` explicite ; campaign_host installe ce chemin dans l’hôte, sa ChatModel et sa fabrique de modèles nommés. Le HOME jetable ne choisit plus la destination des dépenses ; aucun Ledger::of_user parPID utilisé pour ces modèles.
- Les sources complètes restent épinglées par rôle avant la fabrique. Le service est paresseux : identité puis CaptureGate, état de campagne/couverture, Scope B2 nonhumain valide, et seulement ensuite construction du client. L’identité du client construit est revérifiée avant génération.
- connect_llm_with_vertex fournit **l’unique MeteredLlm** avec le Ledger explicite. Aucun second compteur budgétaire ni Scope.reserve externe ajouté ; le Metered existant réserve atomiquement et règle le même reçu. L’inventaire connu réduit sa limite prospective, sans simuler une dépense ni réécrire l’ancien journal.
- state vérifie jourUTC, exclusivité, bornes finies, USD, absence d’exemption privée, tarif attendu et limite prospective cohérente. Corruption, absence de tarif/usage/identité, réserve prospective abandonnée non réglée : UNKNOWN avant client. Les bornes de G ne sont pas recalculées depuis les PID historiques.
- from_inventory vérifie le SHA256 attendu, schema_version1/jour/currency, couverture des lanceurs/routes, coupure commune READY et datéeUTC, racine attendue, bornes et limite cohérentes, provenance. La variante complète KNOWN/READY est qualifiée **sur certificat synthétique** ; elle ne prétend pas transformer le certificat actuel UNKNOWN en autorité. L’entrée réelle exige luciepc et le chemin C7. Sans certificat vérifié, même une Opening numérique ne peut activer le chemin réel.

L’adaptateur consomme le **certificat exact de G**, copié depuis son commit immuable dans les preuves : SHA vérifiéc6a7, UNKNOWN/BLOCKED refusé,0client/0authentification. Aucun fichier credentials lu/copië/affiché/haché. La fonction Vertex depuis l’environnement n’est qu’une fermeture capturée tant que ces gardes ne passent pas ; tous les essais positifs injectent un serveur HTTP local.

## Profil de modèles : éviter la connexion anticipée

Un rouge a montré que **Backend.models.llm construit son client à l’ouverture** via connect_llm, avant les fabriques de l’hôte. La fixture a échoué localement « aucun identifiant Google trouvé » : aucun jeton ni requête Vertex, mais ce chemin ne prouve pas la garde préalable. Il n’est pas réutilisé comme si la fabrique l’enveloppait.

Le profil testé ouvre le backend **sans models.llm brut** et résout le parent par le rôle `large` vers `demo-deepseek-orchestrator` dans le catalogue de l’hôte. Analyste et auxiliaire sont également des sources nommées gardées. Les services LLM bruts des graphes du backend ne sont donc pas déclarés. La ChatModel de repli est exercée séparément sur un PreparedBackend seulement préparé, sans ouvrir de backend Vertex brut ; l’autre hôte emprunte réellement llm_du_chat → large → modèle nommé. Tous les clients du montage restent dans les fabriques gardées.

**Ce profil remplace le choix de repli large vide du premier plan hors ligne** du rapport03. Pour une future tentative, les trois rôles attendent deepseek-ai/deepseek-v4.1-flash-maas/Vertex/global/medium/reasoning_effort/request_extras[], avec alias distincts et parent résolu par large. Pas de Gemini ni Flash-Lite implicite. Ne pas injecter Vertex dans models.llm à l’ouverture en prétendant que ce serait déjà protégé. Le raccord ne qualifie pas des services LLM arbitraires ajoutés à d’autres backends.

## Ce que la fixture démontre

Ouverture **synthétique explicite** : upperSpent2USD et upperHeld1USD, donc limite prospective7USD, jamais un nouveau10USD. Aucun de ces nombres n’est une donnée réelle d’ouverture. Tarifs testés : entrée0.30/cache-écrit0.30/cache-lu0.03/sortie1.20USD par million, versions épinglées ; [grille officielle consultée](https://cloud.google.com/model-garden/partner-models/pricing).

Le faux endpoint renvoie100tokens d’entrée dont20cached et10tokens de sortie : coût attendu **0.0000366USD**, vérifié au règlement et dans le coût du parent B2. L’enfant conserve agent/session/run et ancestor_runs exacts ; même contexte humain ambiant ne rend pas les appels gratuits.

Deux hôtes admis successifs, mêmes trois rôles chacun :6clients/6requêtes HTTP **locales**,12lignes réserve/règlement, coût prospectif0.0002196USD. À la création du second hôte, les0.0001098USD du premier sont toujours présents ; les HOME sont retirés, le Ledger hors HOME demeure. Deux autres hôtes sont refusés (inventaireUNKNOWN, captureabsente) : trois rôles chacun, **0nouveau client/0HTTP/0ligne nouvelle**. Comparaison exacte des six paires et identités faite après la passe. Film du récapitulatif inspecté visuellement, explicitement marqué fixture/non réelle.

Une réserve demandée au-delà du reste prospectif est refusée par le **Ledger atomique existant**,0HTTP/0ligne nouvelle. Sont aussi refusés : tarifs changés, inventaire périmé/nonexclusif, NULL/hash/cutover invalides, région ou client inattendus, absence de Scope, données corrompues et réserve orpheline ambiguë. Le constructeur peut être créé avant un refus du Metered sur une borne supérieure au reste : ce n’est pas une génération fournisseur ; aucune requête HTTP ne part. UNKNOWN/capture indisponible bloquent avant même ce constructeur.

## Rouges et verts conservés

| Source | Résultat et cause |
|---|---|
|254b8ad855|2FAIL/2PASS/0ignored,0.01s : ancien connecteur immédiat construit et appelle le faux endpoint malgré inventaire absent ou nouveau cap10 effaçant l’ouverture3 ; rouge fonctionnel local, pas de paiement |
|0066eb9a05|compilation refusée : alias de source attendu Option<String>, corrigé ensuite ; aucun témoin exécuté |
|3ab48ce090|9PASS/1FAIL/0ignored,0.79s : déclaration Vertex brute ouverte avant fabrique, résolution locale d’identifiants refusée ; diagnostic ci-dessus |
|40678d44e1|9PASS/1FAIL/0ignored,0.77s : harnais supposait models objet alors que le gabarit l’omet ; corrigé vers objet vide explicite, pas de service LLM brut |
|00dc57172f ciblé|12PASS/0FAIL/0ignored,1.65s, validation-xm0kuh5j VERT0/restes[]/nettoyé |
|00dc57172f groupé|25PASS/0FAIL/0ignored,22.25s, validation-yr43au0u VERT0/restes[]/nettoyé |

Le groupe comprend les13régressions existantes A17, refus enfant, capture/identités et cumul indépendant. Le témoin des nouvelles fabriques est une fixture dédiée d’hôtes/clients/Scopes ; **ce n’est pas encore la tâche A17 exécutée par de vrais modèles**, ni la qualification d’un prestataire réel ou de l’arrêt physique/reprise durable.

## Archives et prévol réel

Sous R=~/.cache/rag3weaver-build, mêmes fichiers PC/tablette recontrôlés intégralement taille/SHA. Ce sont des copies de **preuves et Ledgers synthétiques**, aucune copie du registre réel de campagne.

| Dossier | Fichiers | SHA256 proof-manifest.json |
|---|---:|---|
|banc-campaign-red-20261203-254b8ad855|11|41012abd90d194f19fe3447ff489dd7912579c6dadc69b8ca1349b1410af72ac|
|banc-campaign-green-20261203-0066eb9a05|8|303cf607e1a1ea407f3fef0222bf334b4deaf0fd77da6fb48281d3da12a63f65|
|banc-campaign-green2-20261203-3ab48ce090|66|7b6706b7dfa76a08c35a52b3fe448bdc93b049c4d741be69f6da3c69f6440d6b|
|banc-campaign-roles-20261203-40678d44e1|66|e96e0a6aabcc1f793c670cf198cf9a2961c3d81cf6a45c06093d6ceef3588dfa|
|banc-campaign-certificate-20261203-00dc57172f|76|096387184e734e7f1dc553ad036d2e1eeeaaab84b3f0ff7f92a39531a16521cf|
|banc-campaign-final-20261203-00dc57172f|522|fda0388163a2dc265eb73ea88e886a544c30d0e05b80912bb05ba795021dc638|

Dernière archive18 875 321octets : verdict, reçu/film, lignes synthétiques, sources de refus, certificat G exact et verification.json. Relevé post-passe sur le chemin réel : répertoire présent, **prices.json et usage toujours absents**, aucune écriture de banc. Tous les essais Vertex-like sont injectés sur127.0.0.1, aucune authentification ni génération réelle dans la passe finale.

Prévol : **REFUSE, solde réel UNKNOWN/cutoverBLOCKED selon G**, pas de0.10USD disponible prouvé. A2-4 est déposé ace502408e selon TTY mais encore en file au dernier relevé, pas landed ; le magasin attend sa dépendance puis son dépôt§4. Aucun historique, ancien hôte, service ou GPU touché. Aucun SDK réel lancé pour contourner l’incertitude. La tentative reste filmée dès avant appel lorsqu’elle sera admissible ; aucune nouvelle permission de Lucie inventée.

Reprendre dans le même WT/branche banc/03-12-2026-b2-parcours-garde et target de session ; source exécutée00dc57172f, commits suivants documentaires. Pas de job banc restant après cette portée, pas de F9 du couple ni dépôt au pousseur revendiqués. Prochaines dépendances : couverture/coupure complète et certificat admis, §4 magasin livré, puis montage A17 au profil large/named gardé avec prévol complet. Aucun appel avant tous ces critères.
