# Familles documentaires par offre agent : premier arrêt

## Périmètre et état

Branche isolée codex/tty-agent-document-families-04dec, worktree luciepc
/home/lucied/git_workspaces/tty/21-11-2026-tty-card. Base ad1b6fba6b : le vert XLSX
agent d5072c1099 reste historique et distinct. Aucun changement backend.rs,
workspace_documents.rs, FileSource ou raccord catalogue repris par ED.

Témoin publié aa04ce1b7b : nouveau module workspace_document_families.rs et seule
déclaration de module. Même fabrique scriptée et vrais outils que le témoin XLSX ;
sélection dans l'offre réelle, lecture relative, jugement du contenu et du repère,
appel hors source, octets d'entrée observés. Boucle séquentielle arrêtant au premier
cas refusé par le juge ; résultats/outils jamais injectés par le modèle.

Cas prévus : TXT/MD lignes, CSV cellule, PDF texte page1, PDF image NonExtractible,
PDF mixte partial avec avertissement page2, DOCX/ODT paragraphe, PPTX diapo logique,
XLSM/XLS/XLSB/ODS cellules. Ces treize cas sont NON EXÉCUTÉS, non qualifiés.

## Premier rouge conservé et diagnostic

La première compilation native s'arrête sur E0507, fichier nouveau ligne38 :
model_path:String est déplacé d'une fabrique Fn vers le callback move. La fabrique
peut être appelée plusieurs fois et ne peut pas céder sa capture. Correction
identifiée pour reprise : cloner model_path dans chaque invocation de fabrique,
avant la construction du callback, comme captured est déjà cloné. Aucun correctif
ni deuxième essai après ce premier rouge, conformément à l'arrêt demandé.

run_e2e : aucune suite n'a rendu de résultat ; rc1, validation-96z2cm8t ROUGE.
Ne pas appeler cela 0/1/0 fonctionnel ni défaut d'un parseur. Aucun appel agent,
worker ou modèle de ce témoin n'a été exécuté. Aucun verdict par format déduit.

Bruts privés luciepc :
/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-workspace-reader/
families.{source,log,rc}, families-full.log, families-sha256.txt. Journal complet
copié avant rotation, aucune copie vers tablette. Cargo.lock docparsers non suivi
conservé en place. Aucun Vertex/déploiement/dépôt de lot.

## Reprendre

Sur cette branche isolée uniquement, après reprise autorisée de ce rouge : corriger
la capture Fn indiquée, publier le pin, même témoin sous poste cpu avec target propre
existant ; premier rouge fonctionnel à conserver avant toute autre famille.
ED continue sa composition indépendamment, sans importer ce témoin non compilé.

## Reprise autorisée : compilation corrigée, premier blocage d'exécution

Source99983a7239, même branche isolée : seul changement produit du témoin,
let model_path = model_path.clone() dans chaque invocation de fabrique Fn.
Tête681729adcf et distant vérifiés avant correction ; aucun ancien test actif.
Compilation native réussie sous poste cpu32GiB/jobs8/target propre existant.
Aucun diff dans le raccord ED ni dans les parseurs/services.

La boucle a terminé quatre cas avec leurs assertions : words.txt (583, Line1),
words.md (671, Line1), words.csv (CSV ; discriminant, csv row1 col0), words.pdf
(PDF discriminant483, Page1). Pour chacun : offre réelle read_document, quatre
appels du double, vrais outils, refus hors source et octets inchangés. Quatre
preuves détaillées dans families-resume-observed.json. Cela ne vaut pas un bilan
Cargo 4/0/0 : ces cas sont les sous-cas d'un seul test de matrice interrompu.

Premier blocage : image.pdf. Les journaux de runs conservés prouvent les vrais
retours read_document : Document refused: NonExtractible("PDF has no extractible
text; OCR is separate and was not run"), puis refus du chemin ../outside/sentinel.xlsx.
Ce refus PDF est attendu ; il n'est pas le rouge du parseur. Le double appelle
step_done sans produire de report explicite dans la boîte. Après une relance
automatique du même scénario, mailbox.jsonl finit par : fait sans le livrable
demandé (une ligne de l'équipier dans la boîte) : j'attends le superviseur.
La fonction run_teammate ne rend donc pas la main au juge. Cause bornée : le
protocole du double ne satisfait pas la demande de rapport pour ce scénario refusé ;
aucun défaut de lecture ni correction runtime établi. Les appels/réponses du second
pas sont archivés, pas de résultat ni d'identité inventés.

Arrêt au premier nouveau blocage : mailbox et runs sauvegardés sur PC avant SIGINT
ciblé du seul processus de test3071367 ; session sortie1, validation-xj86tzex ROUGE,
aucun test result global. Ne pas compter un test échoué par assertion ni un ignoré.
Pas de relance manuelle. PDF mixte et les sept cas suivants NON JOUÉS ; PDF image ne
possède pas encore de verdict final du juge, malgré ses refus observés corrects.

Preuves privées PC dans le même répertoire : families-resume.{source,log,rc},
families-resume-full.log, families-resume-observed.json, families-image-blocked/
(mailbox, état processus, runs originaux json.zst et décodages), index SHA
families-resume-sha256.txt. Aucun transfert tablette. Pas Vertex/déploiement/dépôt.

Première action utile après reprise de ce rouge : adapter le double dans son seul
module privé pour rendre le refus effectivement observé par un report avant de
clore, sans modifier outils/résultats/runtime ni desserrer l'oracle ; même matrice
ensuite. Conserver source99983 et ces bruts. ED poursuit sa composition séparée.

## Fin de tour : rapport réel acquis, nouveau défaut du double conservé

Reprise autorisée depuis ceb1a93504. Source e46c03bb98 : seul module de témoin
modifié ; le double appelle report avec les réponses réelles lecture/refus avant
step_done. Le juge exige que la boîte contienne le marqueur lu ou NonExtractible.
Le refus PDF, les lecteurs, services, catalogue et raccord ED restent inchangés.

Passe native sous poste : **1/0/0, 25,27s, rc0**, validation-yg_6oyky VERT.
Treize sous-cas atteignent leurs assertions : TXT Line1/583 ; MD Line1/671 ;
CSV csv row1 col0 ; PDF texte Page1/483 ; PDF image vrai NonExtractible sans OCR ;
PDF mixte partial avec avertissement Page2 ; DOCX word/document.xml paragraphe1/739 ;
ODT content.xml paragraphe1/941 ; PPTX diapo logique1, part slide2, paragraphe1/907 ;
XLSM Stock VO row3 col0/VO-00018 ; XLS Types row0 col0/Places ; XLSB datatypes
row2 col0/ab ; ODS Mesures row0 col0/652. Chaque cas sélectionne read_document dans
l'offre réelle, appelle hors périmètre et reçoit le refus ; les13sources restent
inchangées. XLSX reste couvert par le témoin précédent d5072c1099, distinct.

**La fin de tour n'est pourtant PAS qualifiée.** La revue des13outcome bruts après
le test montre ended:"l'agent n'a pas répondu". Chaque double a proposé sept appels :
list_files, read_document, read_document, report, step_done, step_done, step_done.
La boîte possède bien le rapport demandé et run_teammate rend la main, mais le
callback, guidé seulement par le nombre de résultats outil, répète step_done après
sa clôture au lieu de terminer par une réponse sans outil. Les assertions nouvelles
contrôlaient rapport et lecture, pas ce motif terminal. Le vert Cargo est exact ;
lui prêter un succès global de fin de tour serait faux. Aucun défaut parseur ou
runtime n'est établi par ce protocole scripté insuffisant.

Premier nouveau défaut conservé sans correction ni relance : fin du double/oracle.
Le run n'a pas été interrompu cette fois. Pas de nouveau test rouge par assertion :
le défaut est identifié dans les outcomes réels d'une suite dont le juge est incomplet.
Prochaine action utile : renforcer le juge sur une fin attendue et faire répondre le
double sans outil après le résultat step_done ; d'abord conserver un rouge de cette
assertion sur e46c avant correction. Ne pas changer NonExtractible ni desserrer les
assertions de contenu/repères. Aucun build/essai supplémentaire après ce constat.

Bruts privés PC (même répertoire) : families-report.{source,log,rc},
families-report-full.log, families-report-observed.json, families-report-diagnostic.json.
Index des cinq bruts initiaux families-report-sha256.txt SHA
3e3a49db841255270015254d2852ab8cd2e3629e54de31d2d7c0d6f3858caa05
(le diagnostic ajouté ensuite est séparé). Anciennes preuves, y compris interruption
PDF image, intactes. Pas de F9/global/intégration, fournisseur, Vertex ou déploiement.

## Diagnostic discriminant terminal : rouge puis vert sur PDF image seul

Reprise autorisée limitée au double/oracle, pas de matrice complète rejouée.
La relecture des résultats step_done corrige/précise l'hypothèse précédente : les
répétitions précèdent une clôture acceptée. Les deux premiers résultats disent
ok:false, step_done refused: you have not written a word to the user in this turn.
Write your answer first, in the text of your reply [...] (1/2), puis (2/2).
Le troisième est accepté avec answered_nothing par la garde déclarée existante.
Un appel report écrit en boîte mais ne remplace pas le texte de réponse du modèle
requis par la garde. Le double ignore les refus car son branchement n>=4 répète
step_done quels que soient les résultats. Pas de défaut runtime à corriger ici.

Témoin discriminant133511851a : seul cas image.pdf réutilisant exercise, oracle
renforcé ended == "fait sans plan" ET exactement un step_done proposé. Rouge réel
0/1/0 en2,20s, validation-m_0234g7, rc1 : ended == "l'agent n'a pas répondu".
Bruts complets et source conservés avant correction/rotation.

Correction minimale4a3db0a553 : lors de la génération qui propose step_done, écrire
dans le texte de réponse les vrais contenus des résultats lecture/hors périmètre,
puis proposer l'outil. Pas de nouvelle règle de lecture ni résultat fabriqué.
Le refus NonExtractible, les gardes, services, parseurs et runtime ne changent pas.

Même témoin ciblé **1/0/0, 2,50s**, rc0, validation-9qi4265u VERT. Un seul pas,
ended:"fait sans plan" ; cinq propositions list_files/read_document/read_document/
report/step_done, contre sept au rouge. Source intacte ; véritable NonExtractible
PDF sans OCR, refus hors source et rapport contrôlés par les mêmes assertions.
Ceci qualifie la fin de tour PDF image sur cette source, pas la matrice entière
après correction. Les treize cas de lecture antérieurs e46c restent distincts,
avec leur limite terminale historique explicitée ; aucun F9/global transféré.

Preuves PC : terminal-{red,green}.{source,log,rc}, terminal-{red,green}-full.log,
terminal-{red,green}-observed.json dans le répertoire workspace-reader indiqué.
Index terminal-sha256.txt SHA
e67e6a6d2071f9d3ad7b98df5e82405161511cc8be23711d658b20692d89fdaf.
Aucun provider/déploiement, aucun nouveau runner ou diff parallèle ED. Ticket reste
ouvert pour les autres qualifications ; aucune commande de test TTY laissée active.

## Première matrice complète avec fin de tour corrigée : qualifiée

Source exacte5b9f116188e11cb860c52d5ee7801f818aaa5d18, branche
codex/tty-agent-document-families-04dec, tête locale/distante recoupée avant départ.
Aucun changement source pour cette vérification ; double4a3db0a553 et oracle
terminal renforcé133511851a déjà présents. Pas de modification parseur/runtime/ED.

Passe native sous poste cpu, target propre : **1/0/0, 36,09s**, rc0,
validation-itkdud8a VERT. Un test séquentiel contient13cas ; ne pas appeler cela
13tests Cargo. Tous ont terminé leurs assertions : TXT, MD, CSV, PDF texte, PDF
image NonExtractible, PDF mixte partial/warning page2, DOCX, ODT, PPTX, XLSM, XLS,
XLSB et ODS. Repères précis détaillés dans la section précédente inchangés.
Ces13cas couvrent les11autres formats plus les deux cas PDF supplémentaires ;
XLSX reste la preuve agent d5072c1099 distincte, non rejouée ici.

Les13outcome finissent réellement par "fait sans plan". Chaque double propose
exactement cinq appels : list_files, read_document, read_document(hors source),
report, step_done. Un seul step_done, pas de repli "l'agent n'a pas répondu".
Sélection de read_document dans l'offre réelle, octets intacts13/13, contenu/ancre
ou refus attendu, refus hors source et compte rendu vérifiés. Seule la génération
est doublée ; aucune réponse d'outil ou fin du runtime fabriquée par le juge.
Le refus PDF image correct n'a pas été modifié, ni OCR ajouté.

C'est la PREMIÈRE matrice complète avec le correctif terminal. Le vert incomplet
e46c et ses treize fins muettes restent historiques, séparés de cette preuve.
Aucun nouveau rouge lors de cette passe, aucune relance supplémentaire nécessaire.

Preuves privées sur luciepc dans le répertoire workspace-reader indiqué plus haut :
matrix-terminal.{source,log,rc}, matrix-terminal-full.log,
matrix-terminal-observed.json, matrix-terminal-sha256.txt. SHA de l'index5bruts :
f53db4735a74891b862e5fac15c757c60eac0bb0e6ba5151f9f1d4e454293ef1.
Aucune preuve/target copiée vers tablette. Cargo.lock docparsers privé préservé.

Ticket reste ouvert pour suites distinctes (vues divergentes/fallback historique,
installation du sidecar et qualification globale selon procédure). Aucun F9/global,
intégration ou sandbox réseau/FS prêté par ce vert ciblé. ED garde sa composition ;
pas de fournisseur, Vertex, déploiement ou dépôt de lot.
