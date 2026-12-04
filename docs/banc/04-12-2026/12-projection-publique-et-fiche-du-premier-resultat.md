# Projection publique puis fiche du premier résultat BM25

## Verdicts séparés

Source `3ddfdb400c`, branche `codex/banc-catalogue-projection-04dec`, worktree PC
`/home/lucied/git_workspaces/banc/04-12-2026-catalogue-projection`.
Un contrôle natif justifié : **0/1/0, 25,15 s, rc101**. Arrêt au premier rouge,
aucun rejeu, correction de terminaison ou hausse de limite dans cette passe.

**Sur les reçus réels conservés : projection publique, BM25 et ouverture par la
référence exacte du premier résultat acquis dans l'API du double scripté.**
Le juge métier existant passe hors ligne : filtre, connue, inconnue, recherche,
fiche naturelle et même backend, six contrôles verts. 41 vérifications de
provenance/projection/identité/pièces/absence de secours passent au rapprochement.

**Contrôle natif et terminaison complète restent ROUGES.** Le contrôle échoue
après ces actions sur l'assertion de `judge_complete` exigeant un step_done réussi.
Aucun verdict de clôture n'est déduit du vert métier, aucune preuve de frontend
visiteur, IDE filmé, modèle réel ou équipier persistant n'est transférée.

## Contrat public découvert et déclaré par les outils

Constat ED relayé par C7, recoupé : `config.returnFields` projette les données,
`hashsafe` porte l'identité ; la seconde ne promettait pas l'affichage. C'était
une capacité existante, pas un nouveau raccord ED ni une interface parallèle.
Le blocage e34cc6/rapport11 reste fidèle à son ancien rendu sans projection.

Le double prolonge le scénario complet existant, sans nouveau backend de
référence fourni au modèle et sans changer sa normalisation :

1. `backend_templates(query="returnFields")` retourne memory, notebook,
   site-docs et validated-result ;
2. le double choisit dans cette réponse l'exemple notebook et lit son manifeste
   par `backend_templates`, avec `hashsafe` et `returnFields` distincts ;
3. `list_declarations` sur le backend qu'il a créé découvre l'unique déclaration
   d'entité, puis `read_declaration(entities/Vehicule.json)` la lit ;
4. il déclare la projection de ses propres champs, dont l'identité déjà déclarée,
   et relit les octets. Commit produit `859fc6c471f5731df43a300b7478c032b29bb8fe`.

Le rapprochement vérifie que **seul config.returnFields change**, les autres
parties de la déclaration étant égales ; `hashsafe=["ref"]` reste inchangé.
Le champ d'identité vient de cette déclaration réelle, pas du stock du juge.
Le choix de l'exemple et de la projection est une décision **scriptée** : aucune
découverte autonome de DeepSeek n'est revendiquée.

## Requête et fiche réellement jouées

Le prompt visiteur reste exactement : **« Je cherche une 430d xDrive Coupe »**.
Aucun identifiant, returnFields, gabarit ou recette n'y est ajouté. La requête
arrive identique dans `render.meta.query`, sans conversion en filtre de recherche.

`invoke_created_tool`, appel `catalogue-search-3`, joue `atelier-vo/search_vo`.
Le premier bloc Markdown contient maintenant `ref=VO-00001` ; le second
`ref=VO-00022`. Le lecteur n'expanse plus l'UUID court et ne choisit pas une
version. Il prend uniquement le champ d'identité projeté du rang1, puis appelle
**une seule fiche**, `catalogue-search-4`, `atelier-vo/fiche_vo`, avec égalité
exacte sur cette référence. Deux invocations créées au total, aucune route de
secours, accès direct au backend ou lookup secondaire dans le stock.

Cible produit commune `f4c9734360bc`, parent commun `agent-1a23faf7948-1` :
recherche `graph-1a23fafbf3d-57`, fiche `graph-1a23fafbf60-58`.
Même vue courante sans sélecteur explicite ; la fiche atteste
`view={layer:"backend",source:"défaut"}`. Aucun appel de mutation ou autre appel
interposé entre les deux lectures. Cela ne prétend pas un nouveau protocole de
snapshot/génération strict au-delà de cette exécution privée.

Le juge recoupe ensuite le résultat, sans le fournir à l'agent : VO-00001,
430d xDrive Coupe, **11300 TTC**, GAZ+ELEC HNR, Tours. Neuf champs/prix
concordent avec le CSV indépendant ; le vrai reçu `document_range`, ligne API11,
porte BMW, Hybride et `11 300 €`. La référence de fiche égale celle effectivement
reçue au rang1, son UUID complet concorde avec le préfixe affiché. Cas discriminant :
cette hybride n'est pas dans les six annonces du filtre diesel et ne se confond
pas avec la 420d classée seconde. Aucun ID n'a été calculé depuis l'attendu.

## Type de recherche et lecteur

**BM25 lexical**, pas dense/hybride, parsing sémantique ou nouvelle mesure de
pertinence générale. Deux candidats 430d/420d, signaux bm25 seuls, pending0,
partial=false. Les avertissements du moteur sont intacts : séparateurs, mot
court et similarité lexicale0,59 sous0,88. Aucun seuil changé. Cette requête
proche du libellé ne prouve pas une compréhension de reformulations éloignées.

Le lecteur Markdown conserve ordre et valeurs scalaires du rendu. Il refuse
l'ancien reçu sans ref, champ d'identité vide, identité ambiguë et rang1 dupliqué ;
un positif synthétique vérifie la copie exacte d'une valeur opaque. Les cinq
contrôles sont joués avant la construction de l'hôte dans ce même test, sans
attendu métier et jamais comme données agent. La réponse Markdown originale et
ses métadonnées sont gardées ; la vue JSON donnée au comparateur hors ligne est
un décodage explicite des champs projetés, pas une réponse produit reconstruite
à partir de la référence du juge.

## Rouge final et prochaine limite

La boîte produit atteste : `le pas 1 n'a pas abouti : llm context overflow:
6241 tokens, max 4096`. Le wrapper de scénario a déjà lu la fiche puis avance
son état avant de demander au MockLlm final son texte et step_done. Ce mock a
son défaut local4096, distinct du Callback annoncé32768. Il refuse avant
l'émission du step_done. Les pas suivants ne rendent que du texte ; l'hôte
termine « 3 pas de suite sans élément réussi ». Le marqueur d'état stage6 ne
prouve donc pas une clôture réussie.

Le rouge porte sur cette terminaison **du harnais Banc**, pas sur returnFields,
le raccord ED ou l'identité retournée. Ni mock, seuil runtime, plafond payé,
modèle, délai ou politique n'est corrigé ici. Prochain maillon : rendre le
message final du double cohérent avec son contrat de modèle, puis vérifier sa
clôture sur une reprise distincte autorisée. Pas de nouvelle tentative dans cette passe.

30 appels racine conservés : 19 outils du parcours initial et 11 utiles pour
lecture du manifeste, découverte/projection, rattachement recherche, recherche
et fiche. Par rapport au rapport10, six appels de découverte/projection et une
fiche utiles de plus ; aucune sonde directe juge. Le rapprochement hors ligne
réutilise les reçus filtre/fiches et le même juge ; aucun nouvel appel produit.

## Preuves et conservation

Racine PC : `/home/lucied/.cache/rag3weaver-build/banc-catalogue-projection-20261204`.
`verdict.json` sépare natif rouge et API métier verte sur reçus ;
`business-verdict-offline.json`, `customer-proof-reconciled.json`, `reconcile.py`,
`search-extension.json`, `scripted-actual-evidence.json`, négatifs, logs/recettes,
validation et manifeste à allowlist explicite. Common validation-d55hrkam :
ROUGE101, restes[], nettoyétrue.

Les quatre fichiers du manifeste du blocage e34cc6 sont revérifiés sans changement.
Les anciens rouges, le BM25 du rapport10, les films, deux essais payants,
persistance scriptée et inédits restent intacts. Zéro fournisseur payé, hausse de
plafond, dépôt, URL publique, pose ou déploiement. Verdict API distinct du frontend
visiteur/IDE non joué. Ticket parent toujours ouvert.
