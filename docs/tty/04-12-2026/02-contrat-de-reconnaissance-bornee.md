# Reconnaissance bornée des octets : contrat et premier témoin

## Reprendre

PC exclusivement : /home/lucied/git_workspaces/tty/04-12-2026-format-probe,
branche codex/tty-format-probe-04dec, base dca5a00a0d. Ancien worktree concession
conservé intact. Aucun test concession, fournisseur ou dépôt.
Ticket existant porté par ED/Banc :
docs/banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md.
Contrat ED : docs/everything-declarative/04-12-2026/05-formats-joints-et-refus-de-lecture-texte.md.
Aucun de ces fichiers d'un autre propriétaire n'est modifié.

## Primitives et propriété

Propriété docparsers recoupée par orchestration avec CP et Archi : TTY. CP porte
la lecture de code ; Archi l'arrivée des pièces ; ED le contexte et l'action issue
du catalogue. Ici, reconnaissance seule. docparsers::read_workbook sélectionne par
extension ; read_xlsx délègue à calamine, puis parcourt les cellules/formules/styles.
Ce sont des lecteurs complets, pas une reconnaissance bornée à appeler en cachette.
Calamine utilise déjà les primitives ZIP/XML : vérifier leurs possibilités de
lecture et leurs limites avant toute dépendance supplémentaire en correction.

## Contrat proposé, à partager avec les deux déclencheurs

probe_format prend un flux Read+Seek déjà autorisé et des limites, jamais un chemin,
nom de fichier, catalogue d'outils ou fournisseur. Cursor sur les octets déjà acquis
est une adaptation possible ; sans octets/flux utilisables, le propriétaire reste
sur inconnu, sans ouverture disque de secours. La garde de racine/FileSource est
appliquée par le propriétaire AVANT de fournir ce flux.

La sonde rend un fait XlsxContainer ou Unknown(reason), le nombre d'octets lus,
et propage les erreurs d'accès/E/S. Unknown distingue NotRecognized, Incomplete
et LimitReached. Le nom/extension n'est pas une preuve et n'entre pas dans l'API.
XlsxContainer signifie métadonnées de conteneur OOXML reconnues, pas validité
complète des cellules, capacité accessible ou permission de lire le classeur.

Budget proposé : 256KiB d'octets effectivement lus au total, 128 opérations
read/seek, 256 entrées d'archive, 64KiB cumulés de métadonnées XML décompressées.
Budget nul : aucune E/S. Les demandes de lecture elles-mêmes sont plafonnées au
budget restant. Les deux déclencheurs partagent ces mêmes limites et résultat.
Pas de gonflement silencieux de budget, ni parser complet comme repli.

La correction devra reconnaître le type spreadsheetml.sheet.main+xml depuis
[Content_Types].xml, la relation officeDocument depuis _rels/.rels et le workbook
référencé, sans parcourir les feuilles. ZIP seul ou seuls noms de fichiers ne
suffisent pas. Refuser entités externes/DTD et chemins de partie sortant de
l'archive ; borner aussi la décompression et les métadonnées déclarées. Une archive
endommagée, ambiguë, chiffrée ou hors budgets n'autorise aucun verdict XLSX.
L'indice, l'offre d'outil et les droits restent hors de docparsers.

## Témoins avant correction

Vrai XLSX déterministe de la fixture TTY, copié dans les tests de docparsers ;
ZIP vide valide sans classeur ; texte faussement nommé xlsx ; même XLSX présenté
sous un nom texte ; XLSX tronqué ; flux instrumenté vérifiant le budget de lecture
et les opérations, budget nul, source refusant l'accès. Pas de modification des
pièces d'origine. Le témoin s'arrête à sa première assertion rouge ; les autres
cas publiés ne seront pas revendiqués comme joués.

Le premier pin ne fournit qu'une signature de contrat et un stub conservateur
Unknown. Aucun consommateur n'est raccordé et aucune détection n'est livrée.
Arrêt demandé au premier rouge ; pas de correction dans cette passe.
