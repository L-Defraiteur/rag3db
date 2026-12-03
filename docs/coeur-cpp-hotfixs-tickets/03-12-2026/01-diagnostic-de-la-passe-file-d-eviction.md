# File d'éviction : diagnostic de la passe et phases effectivement jugées

Reprise du3décembre à la demande de Lucie. Source moteur figée
`a57fe60a6bdd280d72bce8bb47fe6e5192183a49`, branche `eviction-queue-untouched`,
worktree LuciePC `~/git_workspaces/hotfixs/02-12-2026-file-d-eviction`.
Aucun changement moteur, build ou test joué pour ce diagnostic. Lib installée
conservée ; aucune intégration autorisée ou effectuée par ce constat.

## État réel des phases

| Phase | Preuve | Résultat et limite |
| --- | --- | --- |
| Bâti de tête | J03/pass/build.log | 82étapes terminées, sourcea57 |
| RSS base vide32GiB | J03/pass/witness.xml | 1cas terminé,0failure/error/skip |
| Gestionnaire de tampon | J03/pass/buffer-manager.xml | 8cas terminés,0failure/error/skip |
| Transactions | J03/pass/transaction.xml | 417cas réellement terminés sans failure/error ;2utilitaires sautés et1mesure désactivée NON QUALIFIÉS |
| Classement concurrence connue | J04/known-red.log | ctest1/1 passé675.83s, classement attendu ; pas affirmation que chaque cas sous-jacent est vert |
| Identité moteur native complète | J04/build-id.log | sortieCSV réelle a57/Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF |
| Vector e2e | J04/vector.log et vector.xml | processus0 mais ZERO cas enregistré ; XMLtests0, aucune qualification |
| E2e généraux | fichiers e2e.log/e2e.xml absents deJ04 | NON DÉMARRÉS après refus vectorXML |

J03=`~/.cache/rag3weaver-build/mesures-hotfixs/file-d-eviction-reprise-02dec-03`.
J04=`~/.cache/rag3weaver-build/mesures-hotfixs/file-d-eviction-reprise-02dec-04`.
Leurs resume.log/controller.log/bruts/XML/scripts restent inchangés. J03 termine
ROUGEtransactionXML ; J04 conserve PASSknown-redclassifier puis ROUGEvectorXML
et AssertionError. Aucun résumé synthétique vert ne remplace ces verdicts.

## Premier refus : transactions

Sur420entréesXML :417run/completed,2run/skipped et1notrun/suppressed.
Les deux utilitaires sont exactement
`VectorIndexCrashReopenProbe.OpenInAFreshProcess` (point d'entrée enfant,
variablesPROBE_PATH/PROBE_EXTENSION absentes dans une invocation ordinaire) et
`WalReader.PrintAFile` (outil manuel requérantRAG3DB_WAL_A_LIRE). La mesure
`ReadOnlyOpenTest.DISABLED_MeasureCostOfRevalidationOnABigJournal` est désactivée.
Source relue et antécédents des tickets cœur confirment ces rôles. Ils ne sont
jamais comptés comme tests verts ; le contrôleur strict avait refusé leXML.
Les417cas n'ont PAS été rejoués dans la continuationJ04.

## Second refus : contrat du runner vectoriel

Cause dans MON lanceur de continuation, pas une régression vectorielle démontrée :
appel e2e_test avec le seul argument `--gtest_output=xml:<J04>/vector.xml`.
`test/runner/e2e_test.cpp::checkGtestParams` ne regarde que argv[1] et ne scanne
les fichiers que pour `--gtest_filter=...` ou `--gtest_list_tests`. InitGoogleTest
enlève ensuite l'optionXML ; il ne reste aucun argument de chemin et le runner
arrive à RUN_ALL_TESTS sans enregistrer le moindre cas. Le log dit expressément
«This test program does NOT link in any test case», puis0test/0suite.

Le modèle de passe du rapport du2décembre comportait `--gtest_filter='*'` ;
il a été omis lors de l'ajout duXML dans le nouveau lanceur. La correction de
recette doit remettre ce filtre comme PREMIER argument, XML ensuite. Placer
le filtre aprèsXML ne suffit pas au contrat actuel. Aucun besoin de modifier
le moteur, de reconstruire, d'affaiblir le contrôleXML ou de rejouer les417cas.

Avant une éventuelle nouvelle qualification : nouveau dossier et script figé,
source/arbre/empreintes des exécutables toujours contrôlés, filtre initial
explicite, puis oracle d'au moins1cas réellement exécuté et statut/compteurs.
Vector seulement puis e2e généraux, premier échec arrêté et diagnostiqué. Les
phases déjà acquises ne sont pas rejouées ; aucune autorisation de changer la
lib installée ou master. Le ticket de la file d'éviction reste ouvert.

## J05 : filtre corrigé,74 vrais cas passés et1installation désactivée

Recette2538bf3b6e publiée avant exécution. Même sourcea57 et exécutablesJ04
réempreintés conformes ; aucun rebuild, rejeu417 ou changementSDK. Dossier neuf
`~/.cache/rag3weaver-build/mesures-hotfixs/file-d-eviction-reprise-03dec-05`.
La phase vector a joué74cas/9suites en44.207s,0failure/error/skipped, processus0.
LeXML comporte75entrées :74run/completed et exactement
`small.DISABLED_InstallOfficialExtension` notrun/suppressed. Source
extension/vector/test/test_files/small.test:409 : InstallOfficialExtension porte
-SKIP/-SKIP_STATIC_LINK et requiert http://localhost/extension/repo/. Ce cas
N'EST PAS qualifié et aucun serveur HTTP n'a été posé pour lui.

Le contrôleur exigeait disabled0 et a conservé ROUGEvectorXML/AssertionError.
Aucun cas vector réellement joué n'est rouge, mais pas de qualification75/75
ni réécriture du verdict. Les e2egénéraux restent NONDÉMARRÉS. Les74cas ne
seront pas rejoués pour adapter le contrôle. Suite de recette nécessaire :
inventaire natif des cas avant invocation, noms des désactivés explicitement
figés NONQUALIFIÉS et qualification des seuls cas exécutables ; aucun skip ou
disabled découvert après coup n'est promu en réussite. Une liste de désactivés
n'est pas une autorisation d'installer un dépôt ou de contacter des services.

## J06 : premier échec natif expliqué, inventaire et archive conservés

Recette a6a21495313919967c5138ab276fd756f946bb11, source moteur a57 inchangée,
ELF contrôlé contre J04, aucune reconstruction/requalification des phases déjà
jouées. L'inventaire natif AVANT invocation fixe2126noms :1868exécutables,
258désactivés explicitement NONQUALIFIÉS. LeXML contient exactement ces noms,
sans manquant, ajout ou doublon. Résultat467.291s/processus1 :

| Statut | Nombre | Qualification |
| --- | --- | --- |
| run/completed sans failure | 1552 | Cas réellement passés |
| run/completed avec failure | 1 | DropNodeTableReclaim, échec réel |
| run/skipped après cet échec | 315 | Corps restants interrompus par --gtest_fail_fast, NONQUALIFIÉS |
| notrun/suppressed | 258 | Désactivés de l'inventaire préalable, NONQUALIFIÉS |

Le premier FAILED est transaction~ddl~ddl_empty.DropNodeTableReclaim
(e2e.log:63980 ; total1552passed:65377). Les315lignesSKIPPED apparaissent toutes
APRÈS ce premier échec ; aucun saut antérieur inconnu ni erreurXML n'est masqué.
Leur présence n'est pas le premier défaut : la requête d'assertion a échoué.
Aucun cas sauté ou désactivé n'est compté comme vert, et aucun fichier
qualification.json de réussite n'est produit pourJ06.

### Assertion et limite du diagnostic

Séquence du cas : COPYmovies→checkpoint→mémorisation file_info().num_pages,
DROPmovies→checkpoint→recréation/COPY/checkpoint. La comparaison finale
`num_pages <= s.numPages` renvoieFalse au lieu deTrue. Les nombres de pages
avant/après ne figurent pas dans le brut : aucune quantité ou fuite en octets
n'est déduite. file_info.cpp lit getDataFH()->getNumPages ; c'est un contrôle
de non-croissance du fichier, pas de RSS de la file d'éviction.

La requête suivante sur les noms et longueurs des trois films passe ; cela
ne prouve pas une intégrité générale ni l'absence de tout défaut de récupération.
Le premier constat est donc le réemploi/non-croissance des pages non satisfait,
pas une perte de lignes démontrée ni une corruption attribuée à ce lot.

Même cas/séquence/assertion déjà documentés ouverts dans
[le ticket cœur du14novembre](../../coeur-cpp/tickets/2026-11-14-apres-un-drop-la-table-recreee-ne-reemploie-pas-les-pages-rendues.md).
Ce ticket conserve des rouges3/3 sur deux sources antérieures et note qu'il
était le seul rouge sur1868cas. Le modèle historique noms-apostrophe-pass.sh
avait une exception nominative admise par c7 le18novembre. Cette histoire
n'est PAS transformée ici en nouvelle dérogation ou preuve causale : aucune
comparaison native de référence n'a été exécutée dans ce diagnostic. Ne pas
attribuer une régression à atomic_ref ni innocenter tout le lot par le seul nom.

### Archive et décision de qualification

Archive nouvelle, hors worktree, conservée sur LuciePC ET tablette :
`~/.cache/rag3weaver-build/archives/hotfixs-eviction-queue-03dec-diagnostic-j06`.
43fichiers/184711910octets ; manifesteSHA
abbdd2d626b3b5a3d1fcb0211d327d3b255c865323a2ca921dcb137a77dd5e7a.
Manifestes/SHA calculés après copiePC, puis43tailles/SHA revérifiés sur la copie
locale sans écart. Contient J03/J04/J05/J06, source utile figée et quatre
exécutables correspondant aux empreintesJ04 ; aucune lib du magasin copiée ou
modifiée. [Manifeste](proofs/eviction-queue-j06/manifest.json) et
[classification nominative](proofs/eviction-queue-j06/classification.json) joints.
Les premiers verdicts/J06resumeROUGE restent immuables, sans effacement/rejeu.

État moteur : ciblés RSS1/BM8, transactions417 et vector74 réellement réussis,
classementknown-red1/1 acquis ; e2egénéral1552réussis/1échec et315restants NONQUALIFIÉS,
plus258désactivés. **Qualification moteur complète non acquise ; ticket ouvert.**
Pas de replay417/74/1552, aucun nouveau test/build pour ce diagnostic. G reçoit
ce dossier avant toute décision d'intégration ; sa lib installée est conservée.
Le réemploi des pages relève du ticket cœur existant, sans nouveau doublon ni
correctif élargi sous couvert de la file d'éviction. Toute suite doit fixer
explicitement le périmètre encore non qualifié, pas annoncer1868verts.
