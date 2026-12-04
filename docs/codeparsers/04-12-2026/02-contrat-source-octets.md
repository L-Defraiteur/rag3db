# Frontière des octets de FileSource — coordination

Suite du [ticket pièces existant](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md),
[rouge ReadFileNode](01-read-file-pieces-frontiere-octets.md) conservé intact sur
e48c4c62e6. Nouvelle branche isolée pour le raccord ; aucune édition runtime
avant confirmation du contrat avec TTY. ED garde le conseil et le catalogue offert.

## Inventaire relu sur master d5beef3300

- CP : trait FileSource, WorkingTree et Snapshot, code_tools.rs ; ReadFileNode,
  dataflow/code_nodes.rs. CP ne détient aucun verrou sur le lot lecteur workspace TTY.
- GitCommitSource, history_layers.rs : lit le blob Git, convertit UTF8 strict ;
  aucune API publique d’octets, aucun repli sur le fichier courant à ajouter.
- ComponentFiles, components/a_chaud.rs : lecture texte des composants surveillés ;
  hors raccord initial, pas de nouveau droit aux fichiers de ces répertoires.
- Observed, code_tools/grep_symbols.rs : projection du texte déjà observé ;
  ne possède pas une copie prouvée des octets originaux.
- ReadOnly (backend_code.rs) et Counted (grep_symbols.rs) : fixtures de tests.

Aucune méthode read_bytes/open_bytes/read_bounded de FileSource trouvée. Le
read_file_raw existant retourne aussi du texte ; ce n’est pas un flux binaire.
La fonction git privée retourne Vec<u8> mais n’est ni la capacité FileSource ni
un transport borné ; ne pas la détourner en lecture workspace.

## Proposition adressée à TTY, confirmation attendue

Capacité optionnelle sur FileSource : ouverture d’un Read+Seek+Send déjà autorisé,
avec trois états distincts (Unavailable, Missing, Stream) et erreurs techniques.
Défaut Unavailable : pas de String::as_bytes présenté comme octets source ;
lecture texte existante maintenue sans classification XLSX. WorkingTree serait
la seule première implémentation : mêmes contrôles de chemin relatif, secrets
et clôture canonique avant ouverture ; pas d’ouverture si refus et pas de repli
disque depuis une autre source. Snapshot et projections texte restent Unavailable.

Reconnaissance par la bibliothèque TTY, pas un deuxième détecteur. Budgets par
défaut annoncés dans22cc :256KiB réellement lus,128opérations,256entrées ZIP,
64KiBXML. Résultat XLSX signifie métadonnées du conteneur vérifiées, pas validité
de chaque feuille. Inconnu/limite/erreur restent distincts d’un format reconnu.
La politique de conduite sur un budget épuisé doit être fixée avant implémentation.
Le flux ne crée aucun droit à un autre outil ; ED compose l’action autorisée.

Questions de raccord à solder : pin bibliothèque minimal compatible ; compilation
sans feature documents ; contrat de relecture si le contenu change entre sonde
et lecture texte (ne pas publier un verdict portant sur une autre version).
Le mode brut conserve son contrat de texte exact et ne devient pas un accès binaire.

## Qualification prévue après accord

Trois contrôles initiaux inchangés (XLSX, texte, hors source), puis sources texte
seules, manquant, chemins/secret/symlink, sonde bornée et régressions raw/texte.
Pas de modèle, dépôt en file ou déploiement. Premier nouveau rouge : arrêt et
diagnostic avant suite ; aucun rouge de montage rebaptisé défaut produit.

## Confirmation TTY et première composition

TTY confirme trois états, défautUnavailable, gardes identiques et budgets ci-dessus.
Pin sûr22cc (les gardes XML récentes excluent le premier vert ancien91ea).
Composition minimale : archive.rs/xml.rs/format_probe.rs exacts de22cc et leurs
seules dépendances ; pas de lecteur document, worker, catalogue ou outil ajouté.
WorkingTree ouvre sous son autorité ; Snapshot/GitCommit/Component/Observed restent
Unavailable. Le garde commun read_file_with refuse XLSX reconnu sans conseil,
limite épuisée et I/O sont refus techniques ; inconnu non classé conserve le texte.
La capacité ne promet pas un snapshot atomique en présence d’une écriture concurrente,
comme la lecture texte existante ; aucune preuve de version ne doit en être déduite.
Sans feature documents, pas de reconnaissance ; le témoin de refus exige cette feature.
Mode raw inchangé. Première qualification à suivre, aucun vert présumé.

## Nouveau rouge et contrat renforcé confirmé

Sur0a4d964344, authorized_bytes_are_not_reopened_as_text échoue rc101 :
compteur APItexte=1 attendu0. Arrêt des suites, diagnostic : le précontrôle
rouvrait encore via source.read. Ce candidat n'est pas la qualification finale.
TTY confirme8MiB pour le texte complet, distinct du plafond de sonde256KiB ;
au-delà, refus technique explicite, aucun résultat tronqué présenté complet.
UnknownIncomplete/Limit/IO ne reviennent pas silencieusement au texte lossy.

Correction : le même flux autorisé est sondé puis remis à zéro pour le texte
UTF8 strict borné. Aucun nouvel accès disque par le consommateur. Le flux
WorkingTree vérifie identité/version FD et occurrence avant/après acquisition
(métadonnées longueur/date et, sur Unix, dev/inode/ctime) ; Changed si mutation
observée, pas de promesse de verrou ou d'immuabilité atomique du filesystem.
Témoins ajoutés : mutation→Changed, source texteUnavailable, plafond8MiB,
binaire inconnu nonUTF8. Le défaut raw reste séparé, inchangé.

## Première exécution du contrat renforcé

9PASS/0FAIL/0ignored sur389245b460,0.02s ; les neuf cas incluent les trois
initiaux et le rouge flux-unique devenu vert. Cargo a généré trois liens de
dépendances docparsers dans Cargo.lock ; cette exécution intermédiaire n'est
pas une attestation d'arbre propre sur pin final. Le lock est maintenant publié,
les tests de sonde de22cc sont composés et trois gardes d'autorité ajoutées avant
qualification finale : Missing, symlink sortant, secrets probables.

## Verdict du raccord — qualification ciblée acquise

Source49917e7f41bc3957250da1e2ea10fb5a2042148c, arbre propre et Cargo --locked :
- 13PASS/0FAIL/0ignored,0.03s : trois contrôles initiaux, flux unique,
  Changed, texte-only, budgets et gardes d'autorité, plus témoin TTY exact
  exercé dans le graphe de dépendances verrouillé du consommateur ;
- 31PASS/0FAIL/0ignored,12.73s sous filtre code_tools, dont lecture brute
  texte exact/hash, éditions sous empreinte, chemins et secrets ;
- check minimal rag3db-native,code VERT ; **code implique documents** dans
  le manifeste, donc ce résultat n'est pas une compilation sans documents ;
- check --no-default-features --features rag3db-native VERT,17.72s :
  sans code/documents, pas de référence inconditionnelle au raccord de sonde.

La compilation sans documents ET avec code n'est pas un jeu offert par ce
manifeste. Aucun flag ou dépendance de feature n'a été changé pour la créer.
Les trois modules de sonde sont identiques octet à octet au pinTTY22cc,
comparaison conservée dans composition.json. Ce vert qualifie leur composition
minimale ici, pas les lecteurs structurés ni le worker de22cc.

Preuves uniquementPC : ~/.cache/codeparsers-notes/read-file-bytes-20261204/,
first (3contrôles intermédiaires), same-stream-red (0/1/0), contract
(9contrôles intermédiaires), final-contract, raw-text, minimal-code,
without-code-documents, composition.json et manifest.json. Les erreurs de
montage et le rouge XLSX initial restent dans read-file-pieces-20261204/.
Les logs raw-text conservent aussi leurs avertissements de fermeture FTS dans
les fixtures temporaires ; aucune garantie de persistance n'est extrapolée.

Raccord acquis uniquement pour WorkingTree et les sources qui fournissent
explicitement un flux autorisé ; autres implémentations gardent Unavailable.
Pas de garantie de snapshot atomique en écriture concurrente : Changed signifie
mutation détectée aux contrôles de version, pas un verrou du fichier.
Le refus de lecture texte ne crée aucun outil de lecture structurée : TTY vient
d'obtenir un rouge distinct sur l'offre réelle de41outils, où ce lecteur manque.
ED garde l'indice/catalogue et l'arrivée des pièces ; aucun vert n'est transféré
à ce scénario agent non servi. Pas de modèle réel, de dépôt en file ni déploiement.
