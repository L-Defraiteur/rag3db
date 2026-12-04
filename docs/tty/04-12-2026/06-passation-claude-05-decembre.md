# Passation TTY du 4 décembre — reprise Claude le 5 au matin

## Pause et périmètre

Pause demandée par Lucie : aucun nouveau travail produit, build, essai, appel modèle,
rejeu ou dépôt après cette sauvegarde documentaire. Tout est sur luciepc ; aucune
copie de preuve, commande de projet ou target sur tablette. Arbre principal de
Lucie intact. Aucun worktree/fichier personnel supprimé. A2 landed reste immuable.
Banc seul porte les fournisseurs et parcours réels ; TTY n'a lancé aucun Vertex.

## Réalisé depuis les passations précédentes

Rejeu concession sur copie conservé : code e43487cf4ee12dd2d01df6782355a24df04a9d92,
docs 1092ad4bba3f779b763ec3216b6226b991e42d22, branche
cx-tty-concession-capture-helper-03dec. Preuve limitée au rejeu isolé des reçus Banc,
pas généralisation ni parcours agent complet ; rapport01-compatibilite-du-rejeu-isole.

Reconnaissance bornée et lecteurs documentaires : source bibliothèque
22cc3a47958074c4258ba7af92e75b767cda5d1f, docs
f6104a2f2708f32e2ebc086dbcd673290f83336d, branche codex/tty-format-probe-04dec.
11 tests contenu +1 reconnaissance verts, aucun ignoré ; 17 réponses worker réelles.
TXT/MD/CSV/PDF texte/DOCX/ODT/PPTX/XLSX/XLSM/XLS/XLSB/ODS avec limites et repères.
PDF image NonExtractible ; PDF mixte partiel, pas OCR. Aucune macro/formule exécutée.
Rapports02/03 et ticket familles décrivent limites et rouges conservés.

Raccord workspace : composition CP49917e7f41bc3957250da1e2ea10fb5a2042148c,
merge0814c0fb7d792890ae6bf636369dc493c4f13c94 ; CP garde FileSource/code_tools.
Sélecteur file_source_for_call factorisé en b046625838, relu par Archi : même
CALL_VIEW/WRITABLE_VIEW/read_only/index_gate et fallback historique ; pas nouvelle
garantie fail-closed. Capturer la source sur thread d'appel avant tout worker.

Service46a1e9f34f86a722442455376170dd72fa6b00c4 : 2/0/0 natifs, rc0,
validation-rjde2niz. XLSX réel, cellule/pagination/SHA, hors source refusé, source
texte seule Unavailable sans repli disque. Worker sidecar réel, plafonds explicites.
Pas sandbox réseau/FS revendiquée.

ED a délégué module/offre/dispatch, confirmation C7. Raccord d5072c1099 :
PreparedBackend::describe offre read_document si workspace+worker installé ; dispatch
call_tool_on sur source d'appel capturée. Collision nom intrinsèque refusée.
Même témoin agent auparavant rouge e6d4b603cc (offre absente) : 1/0/0, 2,49s, rc0,
validation-2brkmb7r. Vrai list_files, choix réel read_document, VO-00018 / Stock VO /
Cell row3 col0, vrai refus ../outside/sentinel.xlsx, aucune création/import backend,
source intacte. Modèle seul doublé. Docs ad1b6fba6b7056b483e576cb9df2a05bb2c23d9e,
branche codex/tty-workspace-reader-witness-04dec. ED informé par ticket et message ;
ED reprend sa composition et son indice, aucun raccord parallèle à toucher.

## WIP / premier rouge actuel

C7 demande ensuite les autres familles par même outil agent, branche isolée.
Témoin aa04ce1b7b sur codex/tty-agent-document-families-04dec, documents
64e37eafa6a4c4d65ebb32dc1397e83b085e3611 avant cette passation.
Treize cas prévus (11 autres formats + PDF image et mixte), non exécutés.
Première compilation : E0507, model_path:String déplacé d'une fabrique Fn vers
callback move, workspace_document_families.rs ligne38. Cloner model_path dans
chaque invocation de fabrique est la correction identifiée. Aucun correctif/rejeu
après ce rouge : arrêt demandé respecté. rc1, validation-96z2cm8t ROUGE, aucune
suite n'a rendu de résultat. Ce n'est pas un défaut parseur ni 0/1/0 fonctionnel.
Rapport05-familles-documentaires-par-agent.md, ticket ouvert :
docs/tty/tickets/2026-12-04-lire-les-familles-documentaires-sur-octets.md.

## Chemins PC et sauvegardes

Worktree actif : /home/lucied/git_workspaces/tty/21-11-2026-tty-card
Branche active : codex/tty-agent-document-families-04dec.
Source précédente64e37 vérifiée égale au distant avant passation ; le commit de
cette passation devient le pin de reprise, à vérifier avec git rev-parse HEAD.
Target propre : /home/lucied/.cache/rag3weaver-build/target-cx-tty-wt/21-11-2026-tty-card-crate
Sidecar construit : même target/debug/docparse, nécessaire à l'offre réelle.
Autre worktree préservé : /home/lucied/git_workspaces/tty/04-12-2026-format-probe,
branche codex/tty-format-probe-04dec, HEAD f6104a2f27.
Les quatre branches citées ont leurs SHA distants vérifiés avant cette passation.

Preuves privées à conserver (non publiées) :
/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-workspace-reader
first.* compilation historique ; observable.* rouge offre ; service.* vert composant ;
connected.* et connected-full.log vert agent ; families.* et families-full.log
premier rouge compilation. connected-sha256.txt SHA
5b6187e8adb7fad5a3c177c86762e05794e12a3f5cf3b5515ab6f1410295b736.
Autres preuves : /home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-format-probe
et /home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-03-concession/delivered-compatibility-20261204/.
Deux Cargo.lock docparsers non suivis restent privés et intacts dans les deux
worktrees cités. Pas d'autre modification suivie non publiée constatée. Targets,
bruts, éventuels films et reçus privés restent sur PC, aucun ajout Git de ces données.

## Commandes / verrous / première action utile

Inspection des processus sur PC : aucun run_e2e du témoin ni worker docparse actif ;
aucun processus build/test repéré depuis ces deux worktrees. Aucune commande projet
TTY encore active, aucun verrou poste TTY à maintenir. Ne pas interrompre les autres.
ED garde composition/catalogue/indice, CP FileSource/read_file, Archi politique des
vues et runtime. Le témoin nouveau ne modifie que son module privé et sa déclaration.

Après reprise explicite : relire rapport05 et le diagnostic E0507, corriger la copie
de capture Fn sur branche isolée, publier immédiatement, lancer le même témoin sous
poste cpu avec target propre existant. Arrêter au premier nouveau rouge et conserver
bruts avant rotation. Les familles agent, vues divergentes et F9 restent à qualifier ;
pas de vert transféré des lecteurs bibliothèque ni des contrôles CP. Aucun Vertex,
déploiement, hausse de budget ou dépôt manuel autorisé par cette passation.
