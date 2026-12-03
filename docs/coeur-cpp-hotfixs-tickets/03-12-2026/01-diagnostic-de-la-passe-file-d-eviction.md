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
