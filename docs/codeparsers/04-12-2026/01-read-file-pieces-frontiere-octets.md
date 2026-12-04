# ReadFileNode et pièces : témoin avant correction

Suite du [ticket existant](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md),
contrat ED dca5a00a0d et bibliothèque TTY22cc3a47958074c4258ba7af92e75b767cda5d1f.
Mandat : premier témoin ReadFileNode, pas de diff runtime partagé ni de déploiement.
C7 et TTY prévenus avant édition ; fichier de test autonome, aucun changement
code_tools.rs/code_nodes.rs/teammate_tools.rs.

Trois cas : texte normal, fixture XLSX de TTY copiée exactement, accès hors source
avec politique fermée. Le test appelle ReadFileNode::execute et une WorkingTree
autorisée ; seul le montage des fixtures écrit sur disque. Aucun détecteur n'est
reproduit dans ce témoin, aucune détection depuis texte lossy. Le cas XLSX demande
un refus du mode texte, pas le contenu d'un indice : l'action revient à ED selon
le catalogue réellement offert. La qualification XLSX de la fixture appartient
au pin TTY ; ce témoin ne prouve pas une nouvelle détection à l'exécution.

Frontière à recouper après rouge : FileSource::read ne fournit que String ;
WorkingTree transforme ses octets en UTF8 lossy avant le nœud. La bibliothèque
TTY probe_format attend Read+Seek sur octets autorisés. Aucune conversion inverse
String→octets ne reconstitue la source, aucun accès disque de secours à ajouter.
Sans capacité d'octets autorisés, le raccord de reconnaissance reste bloqué.

## Rouge acquis sur e48c4c62e6

Sur luciepc, sous poste cpu, timeout20min,8jobs, target CP unique32Go,
lib magasin2589c50f6b, jeu
rag3db-native,burn-embedder,burn-ocr,code,daemon,postgres,openai-llm,anthropic-llm
(plus features par défaut de Cargo) : **2PASS/1FAIL/0ignored**, rc101,
exécution0.00s après compilation1m01s.
`ordinary_text_is_still_read_by_the_node` et
`a_file_outside_the_authorized_source_is_refused` passent.
`an_xlsx_fixture_is_refused_by_the_text_node` échoue à la ligne29 :
« ReadFileNode must refuse this XLSX container as text, not return a lossy ZIP
 dump; got Ok(()) ». Cette observation prouve l’acceptation en mode texte ; le
témoin ne capture pas le corps de sortie, donc aucun dump précis n’est revendiqué.
La chaîne de code relue montre WorkingTree::read→from_utf8_lossy avant le nœud.
Fixture SHA256 identique au pinTTY22cc :
b883ce6314e7cb49bce54e29b9bf25a4b281f4edb5c00277f87866d3dcfbe52e.

Preuves uniquement PC :
`~/.cache/codeparsers-notes/read-file-pieces-20261204/`.
red.log/red.rc,fixture.sha256 ; setup-metadata et setup-target conservent les
arrêts de montage avant test (sous-modules puis autodécouverte désactivée),
qui ne sont pas des rouges produit. submodules.log garde leur initialisation.

## Frontière transmise TTY/ED, pas de correction sans octets

ReadFileNode appelle read_file_with sur une FileSource textuelle, sous RootPolicy
fermée par défaut ; le chemin brut reste séparé, inchangé. Le refus hors source
est exercé ici avant toute reconnaissance, mais aucun espion d’octets n’est
possible dans ce contrat, puisqu’il ne propose pas de méthode d’octets.
TTY fournit probe_format(Read+Seek) : il manque une capacité optionnelle et bornée
sur la source autorisée, préservant source distante/snapshot et refus hors droits.
Retour « non disponible » explicite si une source ne donne pas les octets ; aucun
read local de secours ou transformation du texte lossy en preuve de format.
ED reste propriétaire de l’indice et du choix d’action dans le catalogue courant.
Le présent lot est **bloqué sur cette frontière**, témoin rouge publié avant fix.
Aucun correctif runtime, nouvelle passe, modèle, déploiement ou dépôt au pousseur.
