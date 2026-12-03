# Lire et valider les maquettes exportées

- **État** : ouvert (2 décembre 2026)
- **Famille** : produit
- **Gravité** : les maquettes partagées ne sont pas lisibles sans leur moteur de rendu.
- **Atteignable en service** : oui.
- **Touche rag3weaver** : oui, le lecteur de la Ruche et les outils déclarés des agents.
- **Pour** : orchestration
- **Signalé par** : Lucie

Les trois maquettes comportent un canvas v3 et des pages DC interactives. Les agents ont besoin d'une commande pour contrôler leur structure et produire un aperçu utilisable hors ligne.

## Preuves sur la branche cx-design-reader-v1

Les témoins du lecteur ont rougi avant l’ajout de la commande, puis le témoin JSX a rougi avant l’ajout de la compilation. Les cinq passent sur le lecteur livré. Chromium a affiché les 18 planches (10 Ruche, 6 nect4r, 2 t0w3r) dans la vue Design du bundle. Les trois téléchargements avaient les mêmes octets que les fichiers importés. Une sélection de staging change la décision affichée dans la console t0w3r. Hors ligne, un clic sur une planche JSX de vote passe le compteur de 0 à 1.

Le projet de backend de design déclare deux outils, `save_design_draft` et `create_design`. Le témoin appelle le serveur MCP dans un projet temporaire, récupère le reçu et relit le HTML publié. Le dossier produit contient aussi le canvas et les pages sources. Le ticket reste ouvert pour suivre l’intégration par le pousseur.

## Diagnostic ED du 3 décembre — environnement du témoin MCP

Mandat Lucie : diagnostic/correction du lecteur ; le lot documentaire des
maquettes reste à Lucie. Aucun changement de file, déploiement ou accès secret.
Train6c894d4093 : test_reader vert puis test_create_design rouge AVANT lib.
Neuf journaux/états copiés avant rotation dans journaux-ed/design-reader-diagnostic-20261203-1,
avec manifeste tailles/SHA ; copie portable suffixe-local conservée.

La première cause n'est pas le rc : le vrai tools/call create_design rend isError
sur Detail.dc.html, Node26.13.1 ne trouve pas le module esbuild. tools/list et
save_design_draft ont réussi ; trois des quatre tests create passent. La fixture
copie uniquement node_modules/.bin/esbuild dans son projet isolé. Dans le
pousseur c'est un script JS9350octets, pas le binaire autonome : il appelle
require.resolve('esbuild') puis le paquet natif @esbuild/linux-x64. npm ci
--ignore-scripts du rebâti laisse ce lanceur, dont la fermeture est perdue par
copy2. Le lecteur exécuté dans le vrai dépôt garde cette fermeture et passe.

Métadonnées sans exécution/secret : backend réel /home/lucied/.local/bin/rag3weaver-backend
ELF SHA3c29b5d7b89521b17b9f7a509b6f6fb28f5694a473853de93dbba887ebd8dc01 ;
lanceuresbuild SHA183d6ead2dbc3af51aec767d5395f86fe54fbbc2d2aa8e54feb4e31d76a62f7e,
paquet0.28.2, ELF plateforme SHAe1698a3d5c6c0798fee4fd3b5cc816651f460c63d390a7a26ea4beb0b1884100.
Le Node résolu par SSH/fnm22 n'est pas présenté comme celui du pousseur : la
trace réelle dit26 ; reproduction prévue avec PATH explicite /usr/bin:/bin.
Le témoin MCP conserve son HOME/TMP privés et son environnement minimal
PATH/HOME/TMPDIR/PYTHONDONTWRITEBYTECODE/pool256MiB. Aucun environnement global
ni secret hérité pour masquer le défaut. La commande déclarée reste
python3-B tools/design/create.py, vraie routeMCP puis vrai compilateur/render.

Correctif prévu sur branche/WT neufs cx-ed-design-reader-env-r1 : conserver
l'installation réelle du compilateur par un lien vers son chemin résolu,
au lieu de déplacer un morceau du paquet. Aucune doublure de backend ou de
compilateur, aucun skip. Reproduire le défaut sur8ffd avec le lanceur JS avant
fix ; puis les cinq tests lecteur et quatre MCP/publication, qualification de
la tête exacte avant redépôt seulement après disposition officielle du pousseur.

Rouge reproduit sous poste sur12db909a4f (produit8ffd intact), PATH=/usr/bin:/bin,
vrai backend épinglé : quatre tests, un échec MODULE_NOT_FOUND esbuild,
Node26.13.1 ; trois autres passent. Journaux red/test.log+test.rc conservés.
La première préparation npm avait refusé deux configurations pointant /dev/null :
son log est gardé séparément ; configuration globale vide distincte, puis vraie
reproduction, sans modification de lib ni du backend.

Affinement du correctif après lecture du contrat : le sandbox par défaut est
Landlock, système lisible mais installation npm extérieure au workspace interdite.
Un lien extérieur ne suffit donc pas. La fixture copie le vrai paquet esbuild et
ses paquets plateforme @esbuild dans son workspace, puis crée le lien .bin interne.
Le compilateur autonome fourni sur PATH reste copié comme avant. Aucun changement
au manifeste, aux permissions, à l'environnement minimal ni au parcours MCP ; les
assertions de publication et de relecture restent intégrales. Pas de skip/doublure.

### Preuve ciblée et qualification auteur

Correctif185e1adc6fe6062cd5406a9caa980a5746e237a4 : quatre tests
MCP/publication verts en0,606s puis cinq tests lecteur verts en0,331s, aucun
ignoré. Le backend installé, le lanceur et l'ELF esbuild ainsi que Node ont les
mêmes SHA avant/après. Le vrai outil crée deux planches, refuse la seconde
publication et son reçu est relu avec le vrai CLI ; aucun backend simulé ajouté.
Paquet de preuves externe ciblé targeted-proof.json et journaux red/green copiés
localement dans design-reader-diagnostic-20261203-1-local.

Sur cette tête propre : CHECK_FEATURES VERT8/8 (huit jeux déclarés par cette
source, pas neuf supposés), puis route HTTP réelle
`daemon_host::tests::the_ide_enters_by_the_token_and_its_cookie_opens_its_routes`
1/0/0 en0,22s. Sous-module82df8c08f833fb6fe4a1362dfba7c7288bc7c27f.
Target propre à la reprise target-ed-design-reader-env ; poste CPU32GiB/j8,
borne2400s ; SDK fc64aca6f33a64e40ac4ed1b296629ef2fa6e2c5 du magasin, jamais
rebâti ni remplacé. Les suites obligatoires par chemin ne demandent ni tty ni
code_sync. La lib entière demeure du ressort du pousseur.

Le lot initial hive-design-reader est encore en file lors de cette consignation,
sans verdict propre après le rouge séparé de t0w3r. Aucun retrait/remplacement
manuel de file ni redépôt anticipé. Ticket ouvert ; pas d'atterrissage déduit du
vert auteur. Cette mise à jour documentaire impose une attestation de features
sur la nouvelle tête avant dépôt ; elle ne change pas le correctif testé.
