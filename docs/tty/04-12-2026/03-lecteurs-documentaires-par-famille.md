# Lecteurs documentaires réels, reconnaissance et limites

## Reprendre

Source qualifiée : **22cc3a47958074c4258ba7af92e75b767cda5d1f**.
Branche codex/tty-format-probe-04dec, base dca5a00a0d.
PC : /home/lucied/git_workspaces/tty/04-12-2026-format-probe.
Target propre : /home/lucied/.cache/rag3weaver-build/target-tty-format-probe-04dec.
L'ancien worktree concession reste intact. Aucun fichier CP/Archi/ED modifié.

**11 tests de contenu + 1 test de sonde verts**, aucun ignoré. Les cibles
unitaires à zéro test ne sont pas comptées comme preuves. Qualification isolée
par Cargo/docparsers, pas F9 global, réception PJ, catalogue ou outil produit.

Ticket lié : [familles documentaires](../tickets/2026-12-04-lire-les-familles-documentaires-sur-octets.md).
Contrat ED : docs/everything-declarative/04-12-2026/05-formats-joints-et-refus-de-lecture-texte.md.
Ticket de parcours existant : docs/banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md.
Aucun doublon du parcours Banc, aucun test concession, fournisseur ou déploiement.

## Recherche et réemploi avant dépendance

Recherche des lecteurs dans tout le projet Rust avant correction :
- docparsers::read_workbook/read_xlsx/read_values/read_csv : calamine0.38 et csv ;
- documents.rs : réexport et représentation existante, pas nouvelle autorité d'accès ;
- document_views et ReadDocumentNode : lecteurs protégés par racine, pas sonde bornée ;
- pdf.rs::text_of, réservé aux témoins : lopdf0.47 déjà utilisé pour relire les PDF ;
- tests/fixtures/documents : vrais XLS et XLSB existants, origine/licence conservées ;
- la sortie WriteDocumentNode DOCX/ODT est un écrivain, pas un lecteur à annoncer.

Réemploi direct des mêmes versions/primitives : calamine/csv, quick-xml0.42,
flate2 avec le backend zlib-rs déjà utilisé, crc32fast et lopdf0.47 (sans fonctions
par défaut inutiles). Pas de suite bureautique, moteur web, OCR ou modèle ajouté.
ZIP/XML sont bornés dans une primitive commune, sans extraction sur disque.
Le répertoire central est contrôlé avant allocation et seules stored/deflate sont
acceptées ; ZIP64, chiffrement ou fonctionnalités non prises en charge refusées.

## API et formats effectivement lus

`docparsers::format_probe::probe_format(Read+Seek, ProbeLimits)` : fait de format
sur flux autorisé, sans chemin ou indice. La sonde reste **XLSX uniquement**, pas
une reconnaissance automatique de tous les formats de la matrice. Elle vérifie
conteneur/type/relations/workbook, sans parser les feuilles. Le vrai classeur est
reconnu avec 9 238 octets lus et 21 opérations, dans ses budgets. Les autres cas
publiés avant correction sont désormais joués : ZIP vide, texte trompeur, tronqué,
limites de lecture/archives/XML et source refusant l'accès.

`docparsers::document::read_document(Kind, &[u8], Limits)` : extraction réelle en
mémoire. Document contient segments/textes, source anchors, scope et warnings.
Les repères de cellule sont absolus et **0-based** ; lignes, paragraphes, pages et
diapos sont **1-based**. L'identité de l'entrée/occurrence reste chez l'appelant,
qui associe ces repères au fichier autorisé ; aucun chemin local n'est inventé.

| Format | Fixture valide et contenu discriminant réellement lu | Repère et couverture |
|---|---|---|
| TXT | words.txt : Texte discriminant 583 | ligne1, UTF8 strict |
| MD | words.md : titre671, lien network.invalid conservé littéralement | lignes1/3, aucun rendu ni lien suivi |
| CSV | words.csv : CSV ; discriminant, champ quoted | csv, cellule row1/col0 ; dialecte virgule/point-virgule/tab hors guillemets |
| PDF texte | words.pdf : PDF discriminant 483 | page1 ; texte seulement |
| DOCX | words.docx : Paragraphe DOCX 739 & preuve | word/document.xml, paragraphe1 du corps principal |
| ODT | words.odt : Paragraphe ODT 941, deux espaces, fin | content.xml, paragraphe1 |
| PPTX | slides.pptx : Diapo logique un907 avant deux218 | diapo1 => slide2.xml, diapo2 => slide1.xml ; ordre présentation/rels |
| XLSX | stock.xlsx : Réf | Stock VO, row2/col0 ; valeurs en cache |
| XLSM | stock.xlsm : Réf | même cellule, type macro-enabled vérifié, aucune exécution |
| XLS | types.xls : Places | Types, row0/col0 ; fixture FODS convertie par LibreOffice |
| XLSB | issues.xlsb : ab | datatypes, row2/col0 ; fixture calamine MIT |
| ODS | words.ods : ODS discriminant 652 et nombre37.5 | Mesures, row0/col0 et col1 |

Le générateur stdlib écrit des paquets minimaux déterministes et des PDF avec xref,
police et flux de contenu ; image.pdf contient une vraie image1x1 sans texte.
Les fixtures XLS/XLSB ne sont pas réinventées, leurs licences/origines sont copiées.
XLSM est un classeur macro-enabled sans VBA exécutable : pas une preuve d'exécution
ou d'interprétation de VBA, capacité que le lecteur ne possède pas.

PDF image : NonExtractible explicite, **aucun OCR**. PDF mixte : texte page1 et
warning page2 sans texte/OCR ; statut du worker partial. Pas de page silencieusement
perdue derrière un succès global. scope indique les limites : texte principal DOCX,
texte des slides sans notes orateur, valeurs en cache sans calcul de formule,
pas d'images/layout. Les fonctions de compatibilité par chemin restent inchangées
et ne sont pas revendiquées comme offrant ces nouveaux budgets.

## Budgets, refus et isolation

Sonde : 256KiB lus, 128 opérations read/seek, 256 entrées, 64KiB XML décompressé.
Limite atteinte => Unknown(LimitReached), jamais reconnaissance positive ; E/S
réellement refusée propagée, pas de secours disque derrière une source distante.

Lecture : 8MiB d'entrée, 32MiB ZIP décompressé/contenus de pages PDF, 256 entrées,
100000 segments, 4MiB de comptage texte/repères et512 pages/feuilles/diapos.
Validation XML : 4096 éléments par partie, namespace<=4096 et attribut<=65536.
Décompression, CRC, répétitions ODS et plages XML sont bornés avant le lecteur.
Une erreur de limite ne rend pas un résultat tronqué présenté comme complet.

Ces budgets logiques ne bornent pas toutes les allocations d'une bibliothèque
tierce : le témoin hostile a révélé une tentative de **549755813888 octets** dans
calamine. Elle a été stoppée par le processus plafonné512MiB, sans modifier la
source ; la correction refuse désormais cette plage avant calamine et produit
Limit("cell range"). Pour les entrées hostiles, notamment binaires/PDF, utiliser
le worker pipe-only **docparse <format>**, sous politique du propriétaire hôte :

```
timeout 8s prlimit --as=536870912 --cpu=5 --fsize=0 --core=0 --nofile=32 -- docparse pdf
```

Stdin seulement, pas d'argument chemin, stdout JSON extracted/partial/refused,
refus exit1. Timeout/signal/protocole invalide restent des refus techniques à traiter
par l'hôte ; pas des documents vides. Les douze formats ont réellement été lus sous
ces plafonds. Le CLI plafonne l'entrée et le message d'erreur ; l'hôte doit aussi
borner son transport. Cette recette ne revendique **pas** un namespace OS réseau/FS
ou un accès produit déjà gardé. La bibliothèque n'installe pas de limites globales
sur le daemon ; garder cette distinction pour le raccord Archi/CP.

Aucun calcul de macro/formule, DTD/entité externe ou lien distant exécuté. Les DTD
sont refusés et testés. Les graphes, modèles, backend factories et pièces de la
concession ne sont pas modifiés par ce travail.

## Rouges et corrections conservés

- 5c36a8239a : vrai XLSX inconnu, 0/1/0 avant reconnaissance.
- a25fa59add puis6d26c1c6db : erreurs d'adaptation à quick-xml0.42 ; compilations
  refusées conservées, jamais présentées comme rouges fonctionnels supplémentaires.
- 91ea27901a : sonde1/0/0.
- 183635f9d5 : TXT/MD0/1/0 Unsupported ; autres familles0/4/0 avant lecteur.
- 7faafad482 : contenu4/1/0 ; fixture XLSM mal typée, corrigée dans le générateur
  sur0f0392b7c3 ; pas d'assouplissement du lecteur, contenu5/0/0.
- f66495ca76 : contenu5/2/0, DOCX au type trompeur accepté et allocation hostile.
- a00de5b86c : alias de préfixe XML0/1/0, missing slide id.
- a07fecd7d3 : adaptation API resolver refusée à la compilation, corrigée38d4775660 ;
  contenu8/0/0 et sonde1/0/0.
- 1ca065a6bf : PDF mixte0/1/0, page non textuelle omise ; corrigé34c2a5398d.
- 22cc3a4795 : **contenu11/0/0 et sonde1/0/0**, aucun ignoré ; cibles unitaires0
  non comptées. Le worker plafonné est également vérifié par ces tests.

## Bruts PC et suite concrète

Dossier privé : /home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-format-probe.
readers-qualified.{source,remote,log,rc} fixent le pin et la passe finale.
family-readbacks-final.json contient **17 réponses réelles** du binaire de ce pin,
12 extractions nominales, PDF mixte partiel et4refus : image, hostile, inconnu, DTD.
Chaque réponse garde contenu et repère, code de sortie, temps mural réellement
mesuré, octets UTF8 de sortie et SHA source avant/après, tous identiques.
SHA du reçu : 544b063748f4d1fa9f907c62cf34f830f0fc0576e98335150040886a6bc1bf01.
fixtures-qualified.json et dependencies-qualified.lock figent entrées et dépendances.
Index all-proof-sha256.txt :57fichiers, SHA
1e0ef6e5462ef20a74a951c3d6ce86ea966d89295ca584b23337357c6788d1b7.
Les preuves antérieures ne sont pas écrasées. Cargo.lock autonome généré reste
non suivi, privé sur PC avec sa copie de preuve ; aucun fichier personnel supprimé.

Suites sur le ticket lié, sans chantier concurrent chez un autre propriétaire :
1. CP/ED : accès via outil réellement offert et son schéma, refus texte et catalogue
   courant ; ces fonctions ne créent aucun nom d'outil appelable à elles seules.
2. Archi : arrivée de PJ, octets/ranges réellement autorisés, garde avant fetch,
   politique du processus lecteur et transport borné ; pas de repli local.
3. Compositeur : intégrer les dépendances/lockfile du consommateur et qualifier
   ses profils/F9. Le Cargo.lock partagé rag3weaver n'a pas été modifié ici.
4. Capacités non promises : OCR, DOCX autres parties, notes PPTX, rendu, exécution
   macro/liens/formules, ZIP64/encrypté/autres codecs. Elles restent explicites,
   pas transformées en extraction complète ni en succès d'un outil produit.

Aucun dépôt, déploiement, hausse de plafond ou appel Vertex.
