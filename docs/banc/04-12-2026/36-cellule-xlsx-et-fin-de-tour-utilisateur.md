# XLSX : demande utilisateur, cellule et fin de tour — 4 décembre

## Verdict exact

Arrêt au premier nouveau rouge. Le parcours produit atteint une demande utilisateur authentifiée, une seule lecture documentaire, la cellule publiée et une clôture acceptée en un pas. Le test natif reste ROUGE 0/1/0, 22,71 s : sa dernière assertion exige le nom technique `step_done` dans le DOM, alors que l'IDE rend correctement la conclusion métier « Cellules lues et repères publiés. ». Aucun vert global revendiqué, aucune correction de cette assertion ni rejeu après ce constat.

## Pertinence TTY, rouge et correction du double

TTY `4a3db0a553` / documentation `5b9f116188` vérifiés dans Git : écrire la réponse réelle dans la génération proposant step_done satisfait la garde. Aucun import de la matrice TTY ni changement produit.

Sur la base du rapport35/c2179e6286, contrôle renforcé publié `61eef7cab0a6390b205ed5638d77ec025072d4a4` : vraie entrée IDE par code à usage unique du titre utilisateur de fixture, question inchangée, contrôle de fin et non-répétition. Rouge causal 0/1/0, 29,86 s, validation-1eptc_p2 : cellule déjà visible, humain authentifié, mais trois pas sans élément réussi. Film et reçus conservés séparément.

Correction minimale `f99ff6c5612a0cd645b0326b6237ea04b02aa755` : même résultat du vrai read_document comme texte de réponse, puis un step_done succeeded:true. Aucun attendu ou cellule fourni au callback ; le double suit l'indice réellement remis au tour. Deux générations, un appel read_document, un step_done ; aucun report/écriture depuis le juge. Le vrai ended vaut « fait sans plan », dépense zéro, DOM data-running=false. Conclusion unique visible, sans répétition. Le reçu POST de l'UI porte kind=human/client=ide via le vrai cookie utilisateur, et non un by inventé dans le corps. Authentification de test locale, pas une approbation personnelle de Lucie.

## Nouveau rouge du harnais

Validation-dvxd8uru : toutes les assertions de cellule, titre utilisateur, ended réussi, clôture unique et deux générations passent ; seule l'exigence littérale du mot step_done échoue. Le DOM conservé contient read_document, la vraie cellule Synthetic ligne0/colonne0 et la conclusion. Le contrôle ultérieur utile sera d'identifier le composant conclusion et son texte sous le même contrat, pas d'imposer un libellé technique au produit. Cette correction n'est pas faite dans cette passe.

## Film et preuves PC

Dossiers distincts :
- `/home/lucied/.cache/rag3weaver-build/banc-arrival-reader-terminal-red-20261204` : rouge causal avant correction, film compris.
- `/home/lucied/.cache/rag3weaver-build/banc-arrival-reader-terminal-green-20261204` : nom de répertoire prospectif ; verdict natif ROUGE conservé dans run.log et verdict.json. terminal-proof.json contient boîte finale, tours réellement proposés et DOM ; ui-receipt.json, actual-reader.json, model-frames.json, closure.json, export-probe.json et proof-sha256.txt.

Film final inspecté par image extraite à10s : 1920×1080 natifs, 25fps, 15,16s, lecture maintenue huit secondes. Question, outil réel, cellule et conclusion lisibles sans répétition ni bandeau non-humain. Copie exclusive ignorée vérifiée : `/home/lucied/git_workspaces/rag3db/démos/2026-12-04/14-temoin-scripte-xlsx-utilisateur-cellule-fin-tour-1080p.webm`, SHA `a5026c0de93852da9c8ec01119efa5417a9ee3967b62d8eaaf17529da4fcb873`. Films précédents intacts.

Serveur local hors7991 arrêté et rejoint, backends restants vides ; nettoyage pendant panique de l'assertion documenté, pas assimilé à un échec produit de clôture. Registre commun inchangé SHA `1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01`. Zéro fournisseur/appel payé, aucun déploiement, droit produit ou activation publique changé. Le classeur reste synthétique1387octets sous réception privée opt-in4096, pas le stock concession complet. Pas de F9 ni qualification modèle autonome déduite.

## Reprendre

WT `/home/lucied/git_workspaces/banc/04-12-2026-arrival-reader-hd`, branche `codex/banc-arrival-reader-hd-04dec`, code f99ff6c561. Aucune commande active après les deux contrôles. Premier point restant : oracle de rendu sémantique de la conclusion dans ce seul harnais, avec preuve rouge présente ; ne pas rejouer le métier ou les modèles pour cela.
