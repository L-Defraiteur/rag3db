# Réception XLSX, indice et cellule dans le fil — 4 décembre 2026

## Verdict

VERT borné : sélection dans le vrai navigateur → réception XLSX → indice réellement remis au tour → appel réel `read_document` → cellule publiée et visible dans le fil. Témoin natif : 1/0/0, 24,92 s ; confinement validation-2bm3573i VERT. Aucun fournisseur ni paiement. Aucun verdict concession complète, humain authentifié ou clôture réussie n'en découle.

Base ED exacte : `125f672f325607de11d4fad8c312c9045b4a1f74`, rapport ED `efcfebd733`. Source de ce témoin : `2cf0dc727488dd4e696b0ac1394f59fbd4ea3b37`, branche `codex/banc-arrival-reader-hd-04dec`. Pas de modification produit du récepteur/lecteur ; module et aide de capture de test seulement. Les qualifications ED ne sont pas transférées à cette passe ; aucun F9 effectué ici.

## Parcours observé

Sur un hôte jetable en boucle locale hors 7991, question « Quelles valeurs contient la pièce jointe ? Donne leurs repères. », sans chemin ni outil soufflé. Le sélecteur transmet le classeur synthétique de 1387 octets, SHA `7d6df1746542d5302854748d7a95a134fb5027e984cdc36b6fa5be07839d36d9`. Réception privée opt-in plafonnée à 4096 octets ; aucun changement du défaut public.

Le vrai tour propose 43 outils et reçoit `attachment_format_hint`, avec le chemin opaque de sa propre réception et son SHA. Le double suit cette action effectivement offerte ; ce n'est pas une découverte spontanée de modèle réel. `read_document` retourne `attachment-witness-only`, feuille `Synthetic`, ligne 0, colonne 0, sans exécution de macro/formule. La réponse publiée est dérivée des segments du lecteur, pas de l'attendu du juge.

Trois appels read_document et six générations sont conservés. Le chemin utile réception→indice→lecture→publication est atteint, mais ses répétitions n'apportent pas de preuve supplémentaire.

## Film et preuves PC

Dossier : `/home/lucied/.cache/rag3weaver-build/banc-arrival-reader-hd-20261204`.

Reçus : `ui-receipt.json`, `model-frames.json` (tours et catalogue réellement offerts), `actual-reader.json`, `published-proof.json`, `closure.json`, `verdict.json`. Index `proof-sha256.txt`, SHA `cdb433fb23574d8a21b2ebd6208345be1827e6d512db2e77dc3486dab6c6306a`.

Export inspecté : 1920 × 1080 natifs, 25 images/s, 15,60 s ; cellule et repères lisibles sur l'image exportée `export-cell.png`, maintien de lecture de huit secondes. Film copié sans écrasement vers `/home/lucied/git_workspaces/rag3db/démos/2026-12-04/13-temoin-scripte-xlsx-indice-read-document-fil-1080p.webm`, SHA `6c19dddfc9e193c2858062dad58e7b43c28b3495912e36fa434ba4b185073b58`. Copie et git check-ignore attestés dans `demo-copy.json`.

Le worker docparse a été compilé depuis cette composition puis son SHA revérifié. Navigateur et tokenizer publics résolus avant HOME privé. Registre commun inchangé, SHA `1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01`.

## Limites et Reprendre

La requête UI est signée `kind=agent/client=ide` ; le bandeau visible le dit. Aucune identité humaine ni approbation humaine qualifiée. L'indice est éphémère dans le contexte du modèle, pas un message de chat persistant visible.

Le double publie la cellule mais n'émet pas step_done ; l'hôte finit après trois pas sans élément réussi. Clôture de tâche NON QUALIFIÉE, distincte de l'arrêt technique : serveur arrêté et rejoint, backends restants vides, sans panique. Aucun rejeu après ce constat. Les réponses répétées et le bandeau sont conservés dans le film.

Worktree PC : `/home/lucied/git_workspaces/banc/04-12-2026-arrival-reader-hd`. Première suite éventuelle : témoin ciblé de terminaison du double et identité UI sous le contrat existant, avant de revendiquer une tâche achevée ; ne pas rejouer le métier ni lancer Vertex pour régler ces limites. Aucun verrou produit supplémentaire, aucune commande active attendue après le témoin. Les deux essais payants historiques restent intacts.
