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
