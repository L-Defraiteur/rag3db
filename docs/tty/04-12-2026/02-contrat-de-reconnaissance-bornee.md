# Reconnaissance bornée des octets : contrat et premier témoin

## Reprendre

Reprise autorisée ultérieure : [lecteurs et sonde qualifiés](03-lecteurs-documentaires-par-famille.md),
22cc3a4795 ; le premier rouge et l'arrêt ci-dessous restent historiques.


Arrêt au premier rouge sur 5c36a8239ae0da212caf4db450201a636a374224 : 0/1/0, rc101.
Contrat proposé et témoin publiés ; aucune correction ni détection livrée.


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

## Premier rouge observé, arrêt sans correction

Pin témoin : 5c36a8239a, branche publiée avant exécution. Compilation réussie,
0/1/0, aucun ignoré, rc101. L'assertion du vrai XLSX échoue :
Unknown(NotRecognized), bytes_read=0, zéro opération sur la source. C'est l'absence
de reconnaissance attendue du stub, pas une compilation, un skip ou un échec réseau.
Le test s'arrête sur cette première assertion : ZIP sans classeur, faux suffixe,
tronqué, budgets et accès refusé sont publiés/type-checkés mais NON JOUÉS.
Aucun cas négatif vert revendiqué, aucune correction ni relance après ce rouge.

La fixture de 7 648 octets est la copie inchangée de l'export TTY déterministe
sur demande, SHA b883ce6314e7cb49bce54e29b9bf25a4b281f4edb5c00277f87866d3dcfbe52e.
Elle vient du worktree TTY conservé, pas du gabarit ED qui ne porte pas cette pièce.
Aucun lecteur complet n'est appelé par la sonde ni par ce témoin.

Recette PC depuis le worktree ci-dessus, sous poste cpu, 8jobs et8GiB :
cargo test --offline --manifest-path extension/rag3weaver/docparsers/Cargo.toml
--test format_probe -- --exact
 authorized_bytes_distinguish_xlsx_from_zip_names_truncation_and_limits --nocapture
Target propre : /home/lucied/.cache/rag3weaver-build/target-tty-format-probe-04dec.
Timeout10min. Pas de confinement E2E ou de résultat concession revendiqué : c'est
le test isolé de la bibliothèque docparsers.

Bruts privés PC :
/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-format-probe/
before.log, before.source, before.remote, before.rc, fixture.sha256,
dependencies-before.lock et proof-sha256.txt.
SHA du log : e50e2a436e738c69b5d8ade4f37f9c98c0c134832c894760d63719f8a93b0f95.
Le Cargo.lock créé par Cargo reste non suivi dans ce worktree, conservé en privé
sur PC et copié dans les preuves pour figer la résolution ; aucune suppression.
Aucune autre modification non publiée, aucune copie vers tablette.

## Primitives locales vérifiées pour la suite, sans implémentation

La résolution actuelle de calamine0.38 utilise zip9.9.0 et quick-xml0.42.0.
Lecture directe de leurs sources en cache PC, pas de recherche réseau :

- ZipArchive::new indexe le répertoire central avant qu'un appelant puisse lire
  len(). Son read_central_header alloue des collections selon les métadonnées.
  Un simple plafonnement des octets lus puis len() ne prouve donc pas une borne
  d'allocation : prévoir un contrôle borné des compteurs/tailles annoncés AVANT
  cette construction, avec arithmétique vérifiée, ou une primitive plus adaptée.
- ZipFile expose size/compressed_size/enclosed_name et Read. Ces éléments peuvent
  aider à contrôler les parties requises ; leur taille annoncée ne remplace pas
  le plafond réel de décompression. Le helper streaming possède un Drop pouvant
  drainer le flux brut : ne pas l'employer comme si l'arrêt de lecture était
  automatiquement borné. Aucun de ces parcours n'est utilisé par le stub.
- quick-xml fournit Reader::from_reader/read_event_into et Event::DocType. Un
  lecteur d'événements borné peut reconnaître les métadonnées et refuser le DTD,
  sans construire toutes les feuilles. Le contrat de reconnaissance reste à
  implémenter et qualifier ; aucun découpage XML approximatif n'est livré.

Suite à coordonner : valider ce contrat avec ED/CP/Archi avant raccord des
consommateurs. Ici seuls docparsers et ce rapport TTY ont changé ; aucun point
read_file, arrivée des pièces, catalogue/action ou fichier d'un autre propriétaire.
