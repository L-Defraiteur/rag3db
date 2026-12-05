# La conclusion d’un même tour se répète dans le TTY

- **État** : ouvert

- **État** : en cours — correctif rendu qualifié sur branche ; intégration non vérifiée
- **Famille** : produit
- **Gravité** : gêne la lecture et conduit l’utilisatrice à interrompre le tour
- **Atteignable en service** : oui, vérification d’un dépôt indexé dans le TTY personnel
- **Touche rag3weaver** : oui, clôture du tour et affichage
- **Pour** : TTY et architecture
- **Signalé par** : Lucie, transcription du 4 décembre

Après la vérification de l’index, une conclusion a été affichée deux fois, avec une reformulation entre les deux, puis une troisième réponse a commencé avant l’arrêt manuel. La consigne de nouvelles facultatives concerne les appels intermédiaires. Elle ne prouve aucune correction de ce défaut de clôture.

**Diagnostic et témoin.** Avec des réponses scriptées et sans dépôt professionnel, enregistrer les demandes au modèle, les appels et résultats de step_done, les événements texte et le rendu terminal. Discriminer régénération, relance du pas et double rendu du flux. Contrôler qu’un tour qui termine son travail affiche une seule réponse finale, qu’une nouvelle utile peut la précéder, qu’une vraie question suivante reçoit sa propre réponse et que l’arrêt ne produit aucun nouveau texte de conclusion. Ne pas masquer des phrases par similarité.



## Premier constat TTY sur luciepc — 4 décembre

Témoin natif existant à un step_done vérifié :1/0/0 2,40s, validation-8nmq1lpe,
fin utile "fait sans plan". Nouveau témoin rendu67b4b778ed, branche isolée
codex/tty-repeated-conclusion-diagnostic-04dec :0/1/0, rc101. Une production locale
scriptée/une conclusion, un Token, un RunFinished ; si host_copy précède le token,
une occurrence historique ET une occurrence en zone vivante. L'ordre token puis
copie passe. Premier oracle historique seul889aa32 était incomplet ; compter aussi
en_cours révèle le rouge. Aucun correctif produit, arrêt au premier rouge.

Cela discrimine un double affichage possible sans nouvelle génération dans cette
fixture synthétique, pas la cause du signal de Lucie (aucune trace personnelle
consultée). Reformulation/troisième réponse non expliquées par ce seul témoin.
Rapport docs/tty/04-12-2026/07-diagnostic-conclusion-repetee.md : bruts PC,
mécanisme, limites et prochaine preuve native inter-sujets. Note utile/question
suivante/arrêt restent non joués. Pas de déduplication par similarité, de Sairen,
modèle réel, déploiement ni modification runtime partagé. Ticket reste ouvert.

## Suite avec hôte et transport locaux réels

Sources5dbfcc6b3b/755ef61ac3, rapport TTY07 complété. Vrai hôte HTTP+SSE, génération
seule doublée :1/0/0 2,71s, validation-2lako_vj. Un appel modèle, un step_done réel,
304fragments,315trames, une copie host_copy, fin "fait sans plan" ; tokens reçus
identiques au texte émis. Ordre natif observé : tokens AVANT copie, pas de répétition.

Relais TCP/SSE local de TEST vers vrai client flux+Vue, mêmes enveloppes comparées :
ordre capturé→1affichage ; ordre contrôlé retardant tous les Token après host_copy
→2affichages.0/1/0 0,06s, rc101, premier nouveau rouge conservé, arrêt sans correctif.
Une génération/clôture unique peut donc produire deux affichages sous cet ordre,
mais cet ordre n'est PAS démontré sur le multiplexeur natif non modifié. Historique
Sairen/personnel non consulté ; reformulation/troisième conclusion non attribuées.
Bruts natifs, ordres et snapshots visibles privés PC dans conclusion-repetition.
Aucun flux/clôture partagés modifiés ; coordonner Archi avant diff. Ticket ouvert.

## Correctif rendu borné, puis premier rouge de non-régression

17ecc4d8ad : si host_copy précède les tokens, association au seul run agent connu
du tour et présentation de ses tokens tardifs supprimée dans la vue seulement.
Identités/provenance conservées ; aucune similarité ni flux/clôture partagés modifiés.
1/0/0 contrôles deux ordres, réponses identiques dans deux tours et arrêt ; relais
TCP natif capturé1/0/0, un affichage dans les deux ordres (315payloads inchangés).

Tête08f9eacc94 borne aussi copie étrangère/ambiguë : ne pas masquer une autre
occurrence. Suite TTY202verts/1échec/0ignoré, un opt-in privé filtré. Premier nouveau
rouge every_theme_colours_its_circle_cells : oracle confond ⬢ du halo et du cœur ruche,
couleurs observée/attendue concordent avec ces rôles. Aucun défaut produit attribué.
Arrêt sans rejeu/correction après ce rouge, ticket couleur TTY séparé créé.
Rapport docs/tty/04-12-2026/08-copie-conclusion-par-occurrence.md contient preuves,
limites d'association sans run natif dans la copie et reprise. Relais testé17ecc4,
pas retransféré à08f9, aucun vert global/intégration ni correctif Sairen prétendu.

## Tête exacte qualifiée après correction du juge ruche

Source580b30c958 : seul juge de couleur corrigé par position/rôle, attentes couleurs
inchangées. Ciblé1/0/0 ; suite TTY203/0/0 puis relais ciblé1/0/0 sur la même tête,
un affichage dans les deux ordres, sans ignoré dans les suites demandées. Contrôles
réponses identiques en tours distincts et arrêt inclus dans203. Cargo.lock privé
inchangé. Rapport TTY09-juge-ruche-et-tete-tty-qualifies.md, anciens rouges préservés.
Aucun nouveau rouge. Qualification locale seulement, pas d'intégration ni attribution
à l'historique Sairen ; ordre retardé contrôlé toujours distingué de l'ordre natif.

## Revue de composition seule — base origin/master recoupée

Revue du4décembre sur luciepc, branche
codex/tty-repeated-conclusion-diagnostic-04dec, tête source documentaire
0924568748c14f50310d7ec7b395bbffeb250fe3. Après fetch, origin/master vaut
**d5beef3300d43ff3155ad9dcd2a75409dd3e7bda**, également merge-base de cette tête.
La branche complète ajoute73fichiers par rapport à cette base : NE PAS intégrer sa
pointe ni toute son ascendance comme lot conclusion. Elle embarque les lecteurs,
FileSource CP, catalogue ED/backend, anciens témoins et documents concession.
Aucun de ces travaux n'est une dépendance requise du correctif de rendu.

### Périmètre de code reprenable séparément

| Chemin | Reprise nécessaire |
| --- | --- |
| extension/rag3weaver/tty/src/vue.rs | Diff par rapport au master recoupé : état/traitement de présentation par occurrence, arrêt et déclaration du module privé ; correction du seul juge cœur ruche incluse pour obtenir les203verts. |
| extension/rag3weaver/tty/src/vue/repeated_conclusion_tests.rs | Nouveau fichier complet : rouge discriminant, relais de trames natives, contrôles identité/tours identiques/arrêt. |
| extension/rag3weaver/src/daemon_host/teammate_tests/conclusion_transport.rs | Nouveau témoin natif complet, modèle scripté et vrai hôte HTTP/SSE ; aucune dépendance lecteur documentaire. |
| extension/rag3weaver/src/daemon_host/teammate_tests.rs | UNIQUEMENT `mod conclusion_transport;` après `mod command_impasse;`. Ne pas recopier le fichier entier : ses deux autres ajouts workspace_document_families/reader appartiennent aux lots documentaires. |

Documentation liée : ce ticket (provenance initiale db9bcdeccb conservée),
docs/tty/04-12-2026/{07-diagnostic-conclusion-repetee,08-copie-conclusion-par-occurrence,
09-juge-ruche-et-tete-tty-qualifies}.md et ticket TTY du cœur ruche. Les autres
rapports/passations documentaires ne sont pas nécessaires à cette reprise.

Références historiques de code, pour revue et non ordre de fusion :
889aa32a8b96d42500e12480f70c1d41ddb1ace0 (module/jalon initial),
67b4b778ed48c5a2abfcc9430ea4048bae023c9f (oracle zone vivante),
5dbfcc6b3b8658a3a78c6d57541de2751ab4c0c9 (témoin natif + seule déclaration),
755ef61ac3a5d4e497703aa3f592b0c884cbff09 (relais local),
17ecc4d8ad3519fe9af91b1433e88f7cd5b1be33 (rendu/contrôles),
08f9eacc943c6b0df12d3cdf8a27b0c769204571 (copie étrangère/ambiguë),
580b30c958b88ba52343ecf298a6d12856decbaf (juge du thème).
Privilégier la sélection des quatre chemins/hunk ci-dessus à la reprise de l'histoire
complète ;889aa ajoute aussi le ticket alors absent du master, à réconcilier si le
lot orchestration l'a déjà créé. La dernière qualification203+1 porte580b30c958 sur
la composition TTY d'origine, pas une composition nouvelle sur master.

### Dépendances et recouvrements vérifiés par lecture

Le blob vue.rs du master recoupé est IDENTIQUE au blob avant conclusion96c99cb8c5 :
84e7acade67d9e2ed28ab3f11b914eba25366d74. Le diff TTY est donc indépendant des
incréments documentaires antérieurs. Aucun nouveau Cargo.toml, dépendance ou lockfile
nécessaire au lot. tty/Cargo.toml, tty/Cargo.lock, tty/src/{flux,endpoint,client}.rs,
src/daemon_host/{teammate,chat_qui_code}.rs et src/llm.rs sont inchangés entre ce
master et la tête. Les aides natives depot_inscrit/hote et TokenSink/API de transport
utilisées existent déjà dans cette base ; le dev-dependency rag3weaver-tty et les
fonctionnalités code/rag3db-native nécessaires sont existants.

Le relais TTY est opt-in parce qu'il requiert le reçu privé produit par le témoin
natif. Ses entrées ne viennent pas du module documentaire ni de ses fixtures. Pour
une composition future, régénérer ce reçu par le témoin natif puis jouer le relais
sur cette composition ; ne pas intégrer une preuve privée au dépôt ni transférer
les anciens verts. La suite ordinaire filtre ce seul cas, joué expressément ensuite.

Recouvrements à surveiller lors de l'intégration : vue.rs (état/Token/mailbox/juge),
sa déclaration de module et l'unique ligne de teammate_tests.rs sont des points
partagés. Sur le master effectivement lu, aucun changement concurrent de ces blobs
n'est masqué ; ce constat ne vaut pas verrou sur les branches actives ni promesse
sur un futur master. Le ticket existe aussi dans la branche orchestration indiquée
par Lucie ; conserver sa provenance et fusionner les sections documentaires lors de
la composition, ne pas écraser les apports du propriétaire.
Aucun besoin de reprendre backend.rs/backend_tools.rs/code_tools.rs/code_tree.rs,
teammate_tools.rs, workspace_documents, docparsers, gabarits notebook, Cargo racine,
témoins CP/lecteurs ou fichiers d'autres propriétaires. ED garde sa composition.

### Contrôle statique et limites de la revue

Patch minimal des trois fichiers complets et de la seule déclaration native vérifié
par `git apply --cached --check` sur un INDEX PRIVÉ chargé de la base exacte ci-dessus.
Applicabilité statique OK. Aucune application réelle, fusion, branche composée,
commit produit, build, essai ou rejeu effectué ; aucun travail dans l'arbre principal.
Ce contrôle n'est PAS une qualification exécutable de la future composition.
Donc aucun parent ED/documentaire exact à imposer : base minimale recoupée
**d5beef3300d43ff3155ad9dcd2a75409dd3e7bda**, quatre chemins/hunk séparables ;
l'intégrateur devra vérifier la nouvelle base réelle et la qualifier.

Preuves privées PC :
/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-conclusion-repetition/
composition-review.json, composition-minimal.patch, composition-review.index.
SHA du patch minimal :30ca49cf16b181d5f96e131a2937777ef97ebbd1436fff23864b1e0fffb284dd.
Cargo.lock privé docparsers laissé intact : SHA256
c40231838fb42b416b3e8455f66384c1e4625df4cb24084f2a28da56ebe502c8,
identique à l'empreinte conservée avant le juge ruche. Aucun dépôt/queue/déploiement.

## Composition isolée réelle sur master — arrêt de qualification technique

Worktree et branche NEUFS sur luciepc :
/home/lucied/git_workspaces/tty/04-12-2026-conclusion-isolated,
**codex/tty-conclusion-isolated-04dec**. Master fetché et distant recoupés :
d5beef3300d43ff3155ad9dcd2a75409dd3e7bda. Code publié :
**09cf3c8f9ad9d0342a28a58a5a503f8640de33c9**.
Diff confirmé AVANT compilation : exactement les trois fichiers revus et la seule
ligne mod conclusion_transport dans teammate_tests.rs,4chemins,291ajouts/9retraits.
Blobs des trois fichiers comparés à la source0924568748 ; déclaration native seule
vérifiée. Aucun module documentaire, backend, Cargo.toml ou lockfile repris.
Aucune fusion/cherry-pick d'ascendance, enqueue, déploiement ou Sairen.
L'historique de ce ticket est repris de55fb8fff16 pour conserver provenance/revue ;
les rapports07–09 restent dans la branche diagnostique source, non importés au code.

### Résultat exact

Suite TTY sur09cf : **203/0/0**,1,01s, rc0 ; un seul cas opt-in privé filtré,
celui du relais nécessitant un reçu natif. Target propre neuf :
/home/lucied/.cache/rag3weaver-build/target-tty-conclusion-isolated-04dec.
Premier précontrôle df avait pointé ce target avant création et échoué ; diagnostic
conservé, aucune compilation/test à ce moment, chemin d'observation corrigé vers le
parent existant avant la vraie suite.

Premier NOUVEAU ROUGE : lancement du témoin natif via run_e2e.sh sur le même target,
déjà rempli par Cargo TTY. Garde : **target non vide sans provenance**, rc1 du
lanceur, validation-58_1uiv7 ROUGE (code2, restes[], nettoyétrue). Ce target n'a pas
la provenance attendue par le confinement du consommateur natif. Aucun test ou
compilation native de ce lancement n'a été exécuté ; ne pas le compter0/1/0 ni
attribuer ce refus au correctif. Pas de reçu natif nouveau, relais de CETTE
composition NON QUALIFIÉ. Les verts de l'ancienne branche ne sont pas transférés.
Arrêt immédiat sans nouveau target, correction, build ou relance après ce rouge.

### Reprise et preuves

Cause opérationnelle bornée : target créé par cargo test du crate TTY avant la
première admission du consommateur natif. Garder ce target intact ; après reprise
autorisée, choisir un target hôte distinct NEUF pour run_e2e sous poste cpu32GiB/jobs8,
produire le reçu natif sur09cf, puis jouer le relais TTY avec ce reçu sur le target
TTY existant. Ne pas contourner ni falsifier sa provenance, pas d'effacement du target.
La source n'a pas besoin de changer pour cette reprise.

Preuves privées PC :
/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-conclusion-isolated/
source, code-diff.txt, tty-suite.{source,log,rc}, native.{source,log,rc},
native-validation-verdict.json, preflight-diagnostic.txt, diagnostic.json,
proof-sha256.txt (SHA 308587db5db27235d735e3d4d75b90f99505517e6db44e137f7490498b19bfc8).
Aucune commande de test laissée active. Ancien worktree et Cargo.lock privé
/home/lucied/git_workspaces/tty/21-11-2026-tty-card/extension/rag3weaver/docparsers/Cargo.lock
intacts, SHA256 c40231838fb42b416b3e8455f66384c1e4625df4cb24084f2a28da56ebe502c8
recoupé après ces opérations. Pas de copie tablette ni publication de preuve privée.

## Capture native sur target hôte neuf — premier blocage de dépendance

Reprise autorisée après707edb4427, produit EXACT09cf3c8f9ad9d0342a28a58a5a503f8640de33c9.
Tête documentaire707edb4427 : seul diff au produit est ce ticket, aucun changement
sous extension/rag3weaver. Worktree isolé inchangé, aucun changement source.
Target hôte NEUF distinct vérifié absent avant lancement :
/home/lucied/.cache/rag3weaver-build/target-tty-conclusion-isolated-host-r1-04dec.
Sous poste cpu, POSTE_MEM_MAX32G/jobs8, RAG3WEAVER_TARGET_MAX_GO32 ; disque192GiB
libres avant passe. Target TTY précédent ni vidé ni modifié par cette commande.

La garde de provenance ne refuse plus. Nouveau rouge AVANT compilation/test :
Cargo failed to get codeparsers, failed to read
/home/lucied/git_workspaces/tty/04-12-2026-conclusion-isolated/extension/rag3weaver/codeparsers/Cargo.toml,
No such file or directory (os error2). Dépendance path déjà déclarée dans Cargo.toml
et activée par code ; le gitlink existe mais n'a pas été initialisé dans ce worktree
neuf. Pin lu sans modification : `160000 commit 82df8c08f833fb6fe4a1362dfba7c7288bc7c27f	extension/rag3weaver/codeparsers`.
Ce besoin de matérialiser le sous-module épinglé est un prérequis d'environnement,
pas une dépendance aux lots documentaires ni un changement de codeparsers autorisé.

rc1 du lanceur, validation-5_bdyapt ROUGE/code101/restes[]/nettoyétrue ;0suite
rendue. Ne pas compter0/1/0 fonctionnel ou défaut du correctif. Aucune capture
nouvelle, aucun relais joué, aucun vert ancien transféré. Arrêt sans initialisation,
copie de dépendance, modification du pin, relance, F9, dépôt ou déploiement.
Première action utile après reprise : matérialiser uniquement le sous-module au
gitlink du produit09cf dans ce worktree, préserver les deux targets, puis capturer
le natif et jouer le relais avec SON reçu sous les mêmes gardes.

Bruts privés PC (répertoire conclusion-isolated indiqué plus haut) :
native-r1.{source,product,target,log,rc}, native-r1-full.log,
native-r1-codeparsers-{gitlink,status}.txt, native-r1-validation-verdict.json,
native-r1-diagnostic.json, native-r1-proof-sha256.txt (SHA a8affcb9ca7ae90a73e78bbfe65a2bdc8bc98b373935d136a0dcf99b168a8f99).
Aucun test actif après le refus. Cargo.lock privé de l'ancien worktree recoupé intact,
SHA c40231838fb42b416b3e8455f66384c1e4625df4cb24084f2a28da56ebe502c8.
Suite TTY203 du produit09cf acquise séparément, capture/relais toujours non qualifiés
sur cette composition. Aucun accès Sairen/enclave de production/provider/tablette.

## Composition isolée09cf : capture native et SON relais qualifiés

Préparation autorisée après2f427478ee, uniquement dans le worktree isolé luciepc.
Codeparsers matérialisé par clone Git LOCAL --no-hardlinks --no-checkout depuis
l'ancien worktree TTY, source vérifiée propre et possédant le commit. Checkout
détaché exact **82df8c08f833fb6fe4a1362dfba7c7288bc7c27f**, parent et sous-module
propres, gitlink inchangé ; ni --remote, import d'une autre tête ou changement source.

Produit qualifié **09cf3c8f9ad9d0342a28a58a5a503f8640de33c9**, base master
d5beef3300d43ff3155ad9dcd2a75409dd3e7bda. Tête d'exécution2f427478ee : seul diff
au produit, ce ticket documentaire ; aucun diff sous extension/rag3weaver. Les
quatre chemins de code de la composition restent exactement ceux revus.

Préconditions vérifiées avant l'UNIQUE capture : HEAD/propreté sous-module et
parent, dépendance vendor/tree-sitter-scss présente, Cargo metadata --offline
--locked --no-deps rc0, marqueur .arbre-du-target au chemin du worktree hôte,
plafond32GiB, poste cpu mémoire32GiB/jobs8, disque187GiB disponibles. Le marqueur
sous-modules du target est géré par sa garde normale, pas falsifié. Target hôte
/home/lucied/.cache/rag3weaver-build/target-tty-conclusion-isolated-host-r1-04dec ;
le target TTY n'est ni vidé ni utilisé par la compilation hôte. Ancien refus de
provenance et sous-module absent conservés séparément, sans masquer leurs verdicts.

**Capture native1/0/0,1,65s,rc0**, validation-tj2y32gn VERT/restes[]/nettoyétrue.
Vrai hôte HTTP/SSE isolé, modèle seul scripté : un appel modèle, un step_done
réel,304fragments,315trames ; texte reçu identique à l'émis, fin utile
"fait sans plan". Reçu FRAIS native-r2-observed.json, SHA256
4cff89901c061a0fd11df6d49bd4f5611fcd1c130f7bf11dcd121d8e4d49d89a.

Puis uniquement le relais sur CE reçu et le même produit : **1/0/0,0,06s,rc0**.
315payloads comparés dans chacun des deux ordres, **1affichage** dans l'ordre
capturé et **1affichage** quand les tokens sont retardés par le relais de test.
La différence d'ordre reste contrôlée ; aucun ordre personnel/Sairen n'est prétendu
observé. Cas opt-in joué explicitement --ignored, aucun ignoré dans le bilan demandé.
Target TTY existant réutilisé normalement, sans purge ni modification manuelle.
Pas de nouveau test TTY général : ses203verts acquis sur09cf restent distincts.
Ainsi la composition isolée a ses203tests TTY précédents + capture native fraîche
+ relais frais ; aucun vert de l'ancienne branche n'est transféré.

Preuves privées PC :
/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-conclusion-isolated/
native-r2.{source,product,log,rc}, native-r2-full.log, native-r2-observed.json,
native-r2-validation-verdict.json, native-r2-metadata.{json,log},
native-r2-submodule*, native-r2-target*, native-r2-qualified.json ;
relay-r2.{source,product,log,rc}, relay-r2/relay-{natural,delayed}.json ;
native-r2-proof-sha256.txt (SHA 6f68ecada8e3921d88889b587d8da2e07a3730e8729756a14cc94a9eac8b45fc).
Aucun nouveau rouge. Pas de test encore actif. Parent/sous-module propres avant
cette écriture documentaire ; Cargo.lock privé de l'ancien worktree intact, SHA
c40231838fb42b416b3e8455f66384c1e4625df4cb24084f2a28da56ebe502c8 recoupé.
Aucun changement source, F9, file/enqueue, enclave de production, Sairen, fournisseur
ou déploiement. Qualification locale seulement, intégration/landed non affirmés.


## Contrôle SSH synthétique TTY du 4 décembre

Rapport docs/tty/04-12-2026/11-ssh-synthetique-sous-garde.md, source
7b4cfa17f3db8c793945e3f58fdd40ec7e21bdfc : 1/0/0 natif, confinement VERT.
Même expansion Host→HostName dans domaine ; copie synthétique extérieure refusée
par exécuteur et vrai run_command, HOME inchangé. Aucun SSH personnel, modèle,
connexion ni fetch. Refus DNS réel NON reproduit : chemin implicite/configuration
effective et cause fine restent inconnus. Rapport réel préalable a056ef2c19 séparé ;
trois runs/step_done après un seul fetch distincts du défaut de rendu TTY.
Aucun contournement du bac, nouvelle racine, correction runtime ou relance.


## 5 décembre — échec définitif local : premier rouge conservé

Source78d8b2e695201bb434d506d5a2709f9f88e4b076, branchecodex/tty-definitive-failure-diagnostic-05dec.
Rapport docs/tty/05-12-2026/01-echec-definitif-et-relances-de-pas.md.
Natif0/1/0 : 1demande/1commande échouée code73, 3pas/runs,4LlmCall,
3conclusions générées,3step_done false,2host_copy,1ended sur borne3pas.
Le double garde un remaining extérieur non vide : la politique et le prompt
courants annoncent alors un pas suivant. Pas de nouveau travail faisable,
pas de rejeu commande. Écart avec arrêt métier attendu, pas nouveau bug rendu
ni causalité du vrai modèle établie. Premier rouge arrêté, runtime/plafond
inchangés ; aucune réussite fabriquée. Avant tout correctif, contrat terminal
bloqué à coordonner avec Archi. Preuves PC et SHAmanifest au rapport.


## 5 décembre — contrôle remaining vide, refus conservé

Sourceb64cd94d9c1786140ae1b207b4690be45c077e16, branchecodex/tty-empty-remaining-control-05dec.
Rapport docs/tty/05-12-2026/02-cloture-en-echec-remaining-vide.md.
UNE passe native1/0/0 : même commande code73, même demande/done/conclusion,
succeeded:false conservé ; seul remaining de réponse devient vide.
1pas/run,2LlmCall,1conclusion,1step_done false ; ended «fait sans plan»,
teammate_running=false, ni question ni awaiting. Arrêt sans succès métier,
pas attente humaine persistante. Comparaison ancien rouge78d8 :3pas/4générations,
sans rejeu de ce rouge ni de commande. Runtime/plafond/TTY réel inchangés.
Contrat proposé à discuter avec Archi : remaining=continuation entreprenable ;
refus communiqué sans suite locale=remaining vide avec échec conservé ;
attente humaine=protocole explicite, non texte libre. Aucun changement produit
ou nouveau libellé implémenté. Preuves/manifest et limites au rapport.

## 5 décembre — prise ED consigne et variantes applicatives

TTYd647 relu : comportements remaining non vide/vide déjà prouvés, aucun rejeu de commande73 ni de TTY prévu. Verrou recoupé : branche active TTY sur fixtures projects_tests/tty_project_choice, arbre propre au relevé ; aucun diff sur templates/teammate/prompts/system.md, SHA405b2b34…6f18f49 identique àb64cd94d9c. Archi garde contexte projet/projects.rs/teammate.rs ; C7 Step::tool_defs/browser. ED prend system.md et variantes applicatives de chat.rs + gabarits prompts, pas ces zones.

La consigne remaining «what is left» est ambiguë face à une intervention extérieure sans continuation locale. Le système principal est déjà surchargeable via user_prompt(system) à chaque pas. Suite prioritaire : clarification d'échec dans le gabarit livré, puis externalisation des variantes de déclaration/tâche encore codées Rust sur le même user_prompt/fill, sans nouveau moteur. Préserver la règle contenu externe non fiable, y compris avec une surcharge personnelle. Un seul scénario témoin : capture réelle des instructions à la frontière modèle, puis modification des fichiers personnels sur le même hôte/binaire ; pas de modèle réel, matrice ou rejeu du mécanisme TTY. Témoin publié et vu rouge avant correctif.

Rouge exact1a29768d31 : 0/1/0/0,91s, une génération réelle de CallbackLlm capturée ; phrase remaining ambiguë présente, règle d'échec définitif absente. Scope ROUGE101/restes[]/nettoyé, journaux PC teammate-instructions-20261205-red-v1. La phase de surcharge personnelle n'est pas atteinte. Correction produit maintenant bornée à system.md et variantes de chat.rs en gabarits avec user_prompt/fill existants ; boucle/Step::tool_defs/plafonds/projet/TTY inchangés.

Contrôle1d1eedf0d8/green-v1 resté ROUGE0/1/0/1,90s : consigne corrigée reçue, puis deux captures personnelles correctes, mais3générations au lieu2. Diagnostic local avant suite : le double renvoie la même phrase aux deux demandes. teammate.rs3590 compare les reports depuis avant (curseur du précédent tour) et peut retrouver l'ancien report identique ; sa copie n'est pas réémise après la nouvelle demande, puis silent_turn provoque un pas de texte. Log1pas puis2pas et captures conservés. Correction de harnais seulement : deux conclusions distinctes pour les deux demandes ; compteur2 inchangé, pas d'assouplissement ni modification de boucle/garde. Les deux marqueurs personnels et la règle non fiable étaient déjà dans les captures du rouge ; aucune qualification verte déduite.

Révision du diagnostic sur e17f911432/green-v2 ROUGE0/1/0/2,39s : la boîte capturée établit explicitement «relance : le compte rendu dit modifiée, et aucun fichier n'a changé dans ce tour». L'attribution précédente à la déduplication était une hypothèse insuffisamment établie, pas une cause exclusive démontrée du premier contrôle. Nouveau harnais déclenche la garde d'annonce de modification avec son propre texte «consigne personnelle modifiée». Correction strictement locale de ces réponses en «Instructions A/B reçues.», sans annonce de travail/fichier exécuté ou changé ; compteur2 inchangé, aucun produit/garde/plafond modifié. Captures/boîte et rouges précédents conservés, aucune réussite métier déduite.

## 5 décembre — livraison ED texte et variantes sur le chemin modèle

Source qualifiée **c161636f3221b0c6233db22d6d03cf1bd92abf36**, codex/ed-teammate-terminal-instructions-05dec ; produit1d1eedf0d8 inchangé après les deux réparations locales de réponses du double. **1/0/0,1,86s**, un scénario/deux demandes/deux générations, même PID/exécutable : consigne échec définitif reçue, puis system.md/task_code.md personnels pris au tour suivant sans rebuild ; règle contenu non fiable1occurrence à chaque phase. Boucle/Step::tool_defs/plafonds/projet/TTY inchangés. [Rapport ED du5décembre](../../everything-declarative/05-12-2026/01-consigne-echec-et-variantes-modifiables.md). Source principale déjà surchargeable ; six variantes applicatives Rust passées en gabarits via user_prompt/fill existants. Échec conservé, pas attente humaine inventée. Preuves65f/338669B PC SHA623c7139…455776, scope validation-xzthidma VERT0/restes[]/nettoyé. Rouges et attribution initiale révisée conservés ; aucune commande73 rejouée, modèle réel, matrice, F9/file/déploiement. Ticket ouvert pour ses autres suites, pin/proof pour composition explicite.
