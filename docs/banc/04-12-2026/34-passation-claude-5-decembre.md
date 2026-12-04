# Passation Banc — 4 décembre, reprise Claude du 5 décembre

**PAUSE Lucie appliquée.** Plus aucun travail produit, build, essai, fournisseur,
relance, déploiement ou dépôt. Cette passe fait seulement inventaire/sauvegarde/
passation. Reprendre uniquement après levée explicite de la pause. PC exclusivement ;
aucune commande de projet/copie nouvelle vers lucie-tablette.

## Où reprendre

Worktree actifPC : **/home/lucied/git_workspaces/banc/04-12-2026-visitor-bindings**.
Branche : **codex/banc-visitor-bindings-04dec**.
HEAD avant cette passation : **596a23533b6181a988ff873ca8b8b4fa94415357**, distant
vérifié identique, arbre propre. Le commit de cette passation est poussé et son
SHA distant communiqué dans la réponse de pause ; gitlog du présent fichier le
retrouve sans supposer que le SHA précédent est la dernière tête.
Dernier code visiteur qualifié : **b636a597cc**, rapport32 ; dernier état produit
avant préparation : aucune nouvelle modification après cette qualification.
Le rapport33 est une préparation RO, pas une composition ED/TTY ni un GO payé.

Tickets porteurs, à compléter plutôt que dupliquer :
- docs/banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md ;
- docs/everything-declarative/tickets/2026-12-03-servir-un-site-depuis-un-backend-cree-par-les-agents.md.

Lire d'abord rapports31,32,33, puis le ticket parent et les instructions de reprise
orchestration/docsREADME. Ne pas importer aveuglément une autre branche ou relancer
les nombreux rouges historiques. C7 centralise la coordination ED/TTY/Archi.

## Réalisé et preuves depuis les anciennes passations

Les passations nommées précédentes retrouvées dans le dépôt sont anciennes
(13/16novembre) ; l'état courant est décrit par les rapports datés, notamment
les33rapports du4décembre. Principales acquisitions du jour :

- Catalogue scripté par vrais outils : normalisation persistée et rapprochement
  TTY consignés08, référence publique projetée, recherche BM25→fiche, clôture13.
  Les décisions du double ne sont jamais attribuées à DeepSeek.
- Collecteur de concession_attempt passe par vraie boîte/autorité de tâche pour
  invoke_created_tool ; refus backend réellement créé par autre tâche, legacy
  run_graph préservé. OuvertureUTC4 préparée séparément, mois conservé (15).
- Capture du vrai profil jusqu'à barrière pré-SDK,aucunclient/réserve :17.
  Première image utile et encodeur avant génération, filmHD inspecté. Ce reçu
  d'ancienne composition n'arme aucune future tentative.
- Découverte du contrat local ED bad60a46b5 via recherche routes, README et deux
  fichiers réellement indiqués, sans chemin exemple soufflé (22).
- Livraison du site par les outils des agents scriptés sur leur backend créé :
  vue puis routes, chacune relue exactement via le même nom/backend. Transport
  local existant, aucun site/route produit par le juge ; API6checks indépendants.
- Parcours navigateur31 : recherche/filtre/fiche puis modification explicite TEST
  du stock jetable et mêmefiche relue11300→12345. Fermeture mêmeinstance attestée.
- Défaut de liste périmée jugé rouge sur les reçus31 AVANT correctif ; vue scriptée
  corrigée32 : après relecture de fiche, vrai filtre du même backend relu. À12345,
  VO-00001 sort de la liste<12000 ; VO-00022/9400 reste. Pas de prix fabriqué enUI.
- Films accessibles dans le principalPC/démos ignoré, copies sansécrasement et
  SHA égaux ; aucune branche/commit du principal touché. Voir chemins plusbas.
- Préparation minimale33 pour futur pin composé ED/TTY, dépendances/porteurs
  explicites, hypothèse nouvelle, budget réel relu, aucune dépense/test nouveau.

Les rouges de harnais et leurs diagnostics sont tous conservés dans rapports16–30 :
collecteur≠catalogue de tour, snapshot tardif manquant puis collecte corrigée,
comparaison bool/numérique, HOMEprivé sans identitéGit, declare_set horscontrat,
JSONvisiteur≠Markdowntâche, arrêtHTTPtexte, fiches/schéma/contenu de fixture.
Ils ne sont pas des régressions moteur démontrées. Ne pas réécrire leurs verdicts.

## Tests réellement exécutés et limites

| Preuve | Résultat effectif | Limite |
|---|---|---|
| Clôture scriptée catalogue13,code231286a942 | 1/0/0,10,24s,aprèsrouge contexte | natif,outilsréels,modèledoublé |
| Collecteur15,22bc2faed7 | rouge0/1/0 puis1/0/0,16,53s | autorité tâche,cibleétrangèrerefusée,pasvisiteur |
| Capture17,fa3068e3e7 | 1/0/0,17,68s | vrai profil,barrièreoffline SDK0,aucun payé |
| Corrélation21,21a2947302 | 8/8Pythonrc0 +vraitranscript | historique natifrouge inchangé |
| Découverte22,38aafdd281 | 1/0/0,1,83s | inspectionseule,aucunsitealors |
| JSON26,236b1414d6 | 8/8Node surreçu réel +texte1/0/0 | frontièreJSON/Markdown distincte |
| Prix27,d5c73ab2e2 | rouge puis1/0/0,0,04s | décimal exact,pasnull/texte→zéro |
| Mutation31,faef9ee965 | 1/0/0,0,24s | vrai stockisolé100→12345,providerabsent |
| Visiteur31,faef9ee965 | 1/0/0,33,57s +19rapprochements | fiche rafraîchie,listeencorepérimée |
| Cohérence32,b636a597cc | jugerouge sur31, puis natif1/0/0,47,86s +5/5juge | uniquechangementcontrôlé,filtreactif |

Pas de F9/global/intégration de ce lot Banc à déduire de ces tests ciblés.
Pas de nouveau payé le4. Dense/sparse/pertinence générale nonqualifiées : recherche
catalogue BM25 lexicale. Pas de succès DeepSeek ou d'enfant Ruche persistant
prêté au double. Le vert32 ne prouve ni rechargement complet de page, ni live
refresh automatique, ni autorité publique. La fiche reste JSONbrut/métadonnées.
Une fiche déjà sélectionnée peut rester affichée hors du filtre tandis que la
liste respecte celui-ci. Ticket site reste ouvert pour ces autres limites.

## Deux vrais essais immuables et budget

R=/home/lucied/.cache/rag3weaver-build.
- R/banc-concession-deepseek-first-20261203-shorttmp :0.03420102USD,
  sortie8192/8192,JSONwriteincomplet,deadline admission ensuite. Pas de catalogue
  livré, pas délégation attestée. Finish assemblé conservé, SSEindividuels manquants.
- R/banc-concession-deepseek-second-20261203-utc :0.01385112USD,
  refusmonthlycap scout en vol, inspections sans catalogue livré ni délégation.
  UTC3 malgré film nommé aprèsminuitParis. Aucun troisième payé.

Dernier relevéRO33,UTC4T14:13:44Z : canonical
/home/lucied/.local/state/rag3weaver/demo-campaign/usage/2026-12.jsonl,
46lignes/23reserve+23settle,held0,touteschargesUTC3 ; mois**0.05758230USD**,
monthly_cap**0.10**,reste**0.04241770USD**,daily10,essai≤0.10. Relire au moment
réel, aucune marge future garantie ; pas de nouveau crédit0.10 par hôte.
SHAledger1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01.
Aucun registre/prix/ancienmarqueur effacé, modifié ou réarmé. Historique GUNKNOWN
nonréécrit ; les règles Lucie/Banc seul bornent les relevés récents.

## WIP/blocages et première action utile après reprise

Dernier mandat prépare seulement le parcours réel minimal. Sources séparées :
EDafb68ac644de862f4d2c1ed7a6e070543d1a0879 (catalogue dynamique/ajouts et retraits),
TTYd5072c1099e07c666fcab0b610fce9c73498bb70 (read_document workspace autorisé).
**Pin compatible et preuve composée attendus d'ED** ; ne pas créer une deuxième
union. Première action : obtenir/relire cette livraison par C7, puis composer
sur worktree Banc distinct selon les réservations, sans transférer leurs verts.

Prérequis concrets Banc ensuite, gratuitement avant tout fournisseur :
1. docparse frère du binaire exécuté **absent du target Banc au dernier relevé**.
   Installer/construire depuis sourcecomposée, prouver disponibilité et vrai outil
   offert par rôle ; code active documents/Linux. timeout/prlimit présents.
2. Vraie lecture du classeur du projet par FileSource autorisée : occurrence,
   path/SHA et ancresCell/feuille/ligne/col ; pagination mêmeSHA et refushorsportée.
   Aucun modèle forcé à créer un backend ou lire un lecteur donné par le prompt.
3. Recalcul input_bound/réserve natifs avec cataloguefinal ET scout en vol ;
   marge mensuelle0.04241770, pas effacementcoûts/holds/réinitialisationScope.
4. Profil exact DeepSeekv4.1flashMaas/Vertex/global/medium/without_retry,
   Sourcesrôles/Scopehérité/Ledgerunique/unMetered. Délai120s borne admission,
   pas garantie d'arrêt physique d'un client déjà admis ; ne pas augmenter.
5. CaptureHD fraîche de la future tentative, imageutile durable/encodeur validé
   avant génération/client, preuvesexport ; ancien film ou prévol ne suffit pas.
6. Entréeprospective distincte et ouvertureUTCcourante ; historiquesfirst/second
   ne sont pas réutilisables. Aucun nouveau marqueur ni entrée payé créé ici.

Prompt préparé33 reste minimal et identique aux deux drafts303octets conservés
(original84 +besoinNL +deux chemins de pièces). Le modèle choisit outils,
transformation persistée, forme/déclarations et délégation ; oracle indépendant
accepte un parcours pluscourt. Capture système rendu/catalogueparrôle, vrais
retours et premier manque. Oracle/CSV/attendu/TRANSFORM/référence horsportéeagent.
Sources et pièces seulement, pas recette concession dans système/utilisateur.

## Chemins PC et sauvegardes à préserver

| Worktree | Branche | HEAD poussé avant passation |
|---|---|---|
| banc/04-12-2026-visitor-bindings | codex/banc-visitor-bindings-04dec |596a23533b6181a988ff873ca8b8b4fa94415357|
| banc/04-12-2026-real-capture-barrier |codex/banc-real-capture-barrier-04dec|cfcc453983aa4b29abe857c0e9d95ca807a37a19|
| banc/04-12-2026-collector-day4 |codex/banc-collector-day4-04dec|cd493ee9afdb712039fbaf1d0210eae5449e0af9|
| banc/04-12-2026-scripted-termination |codex/banc-scripted-termination-04dec|8032354582247e205fe77f61ecd748ae72a9b2f0|

Préfixe absolu de ces worktrees : /home/lucied/git_workspaces/.
Inventaire privé complet : R/banc-pause-20261204/inventory.json :25worktreesBanc,
13branchesnomméespropres avec HEADdistants vérifiés égaux,12archivesdétachées.
Tous leurs commits détachés sont contenus dans des refs de suivi distantes ;
aucune suppression/reset/checkout n'a été fait pendant la pause.

**Reste ancien nonpublié conservé en place**, pas WIP produit courant :
/home/lucied/git_workspaces/banc/22-11-2026-essai6 est détaché08f0464431044d675509359953057facd89b5a62 ;
gitlinkcodeparsers attendu82df8c08f833fb6fe4a1362dfba7c7288bc7c27f, module
checkoutcdc7396647a2b0f906303070ff60ed51a569567e, lui-même propre/détaché et
contenu dans2refs de suivi distantes. Ne pas le resetter ou commiter ce gitlink
par accident. État sauvegardé R/banc-pause-20261204/historical-submodule-state.json.
Aucune édition de source Banc unique nonpubliée constatée ; aucun travail d'autrui
publié pour nettoyer cet état. Pas d'exemplaire unique nouveau sur tablette.

Preuves/vidéos/targets restent privés, jamais dansGit ; ne rien supprimer :
- R/banc-visitor-stock-final-20261204 (vert31) et R/banc-list-coherence-native-20261204
  (vert32), R/banc-list-coherence-red-20261204 (contre-exemple31) ;
- R/banc-concession-preparation-ed-tty-20261204 (prompt/provenance/budget/gates33) ;
- R/banc-real-profile-hd-barrier-fixed-20261204, collector-green,stock-mutation-*
  et tous les autres banc-* historiques ; leurs logs/manifestes gardent les rouges ;
- Target propre Banc : R/target-banc/02-12-2026-equipe ; lib depuis lib-pin.txt
  du R concerné, ne pas deviner une autre lib. Reprises lourdes par posteCPU,
  mémoire32G,j4,confinement ; aucune compilation pendant la pause.
- /home/lucied/git_workspaces/rag3db/démos/2026-12-04/11-concession-scripte-recherche-filtre-fiche-prix-recharge-1080p.webm,
  SHA fad745df5d9026fc321ae341dc6d68a1e30ffe560c8ece248b65982c45d8fd35 ;
- même dossier/12-concession-scripte-liste-filtre-coherents-apres-stock-1080p.webm,
  SHA dfae1c597957c45521725cd0023ed2e3c247f04aeb98be055ddf2fa190490aa8.

## Arrêt, commandes et consignes fermes

Aucune unité Banc running observée ; aucun processus dont cwdestworktreeBanc ou
exécutabletargetBanc observé (métadonnées seulement, aucunargv/environlu).
R/banc-pause-20261204/running-units.txt et inventory.json gardent le relevé.
Pas de commande de projet à interrompre, pas de lotdéposé ni verrou runtime
annoncé à maintenir. Aucun équipier Banc actif ; ED/TTY/Archi sont coordonnés parC7.
Aucun service de nos témoins laissé en écoute (fermetures31/32 attestées).

Ne toucher ni7991 ni stockréel ni secrets/JSONADC (aucunelecture/copie/stat/hash),
ni principale branche deLucie. Pasdeforce/rebaseamendpoussé/fusion/file/suppression.
Toute reprisePC,branchestargetspropres, préserver les lots des autres. Aucun appel
modèle ou paid depuis cette passation sans reprise et prévol effectif ; jamais
une relance identique pour voir. Pause après publication/vérification de ce fichier.
