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
