# Passation Archi du 4 décembre 2026 pour Claude, reprise du 5 au matin

## Pause explicite et point d'entrée

**PAUSE demandée par Lucie : aucun nouveau travail produit, build, essai, appel
fournisseur, relance, dépôt ou déploiement.** Le 5 au matin est une destination de
passation, pas un GO à heure fixe. Attendre la reprise explicite de Lucie/orchestration.
Tout se fait ensuite sur **luciepc exclusivement**, jamais tablette ni arbre principal.

Rapport absolu PC :
`/home/lucied/git_workspaces/archi/04-12-2026-passation-claude-05dec/docs/rag3weaver-archi/04-12-2026/09-passation-claude-05-decembre.md`.
Branche de cette passation : `cx-archi-passation-claude-05dec-r1` ; son SHA exact est
celui vérifié au distant après le push final (ne pas inventer son propre hash ici).
Base documentaire4b82d2c8e209e877c384c8b01f7627bd7efcf935. Aucun code produit apporté
par cette sauvegarde. Aucun merge, force, mouvement de file ni commit dans le principal.

Ticket principal toujours OUVERT :
`docs/banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md`.
Suivre ses sous-sections réception PJ, catalogue/format et les rapports02–08 de ce
répertoire. Ils peuvent se trouver sur la branche du lot plutôt que master. Les
SHA/branches ci-dessous sont les ancrages, pas une invitation à tout cherry-pick :
les branches de prototypes se recouvrent, les compositions réelles ont leur porteur.

## Réalisé depuis la précédente reprise/passation

### Arrêt de quota visible dans le vrai fil

Source7631cc46d02b14da954de5c9e41680818863e97b, branche
cx-archi-task-terminal-quota-04dec-r1 ; preuves e37fa3d0974df398d5b5ddab15cc3967587fbd78
sur branche suffixe -proofs. Rapport01-fin-de-tour-sur-quota.md sur cette branche de
preuves, pas nécessairement présent dans la présente branche documentaire.
Vrai refus Ledger privé, receipt host ended→API→DOM visible dans les deux modes,
fin de TOUR distincte de réussite, autre tâche isolée. 18/0/0 en32.72s + F9exact9/9,
validation-w4he26_4VERT/nettoyée/restes[]. Rouges précédents conservés. Pas de reprise
provider ou hausse de plafond. Ticket quota Banc reste ouvert jusqu'à intégration
vérifiée ; ne pas déduire une fusion de ces preuves privées.

### Pièces jointes : preuves de la rupture puis réception sur workspace

Contrat5c3a6b6efd : le vrai sélecteur Composer accepte déjà les non-images ; l'ancien
TaskThread les envoyait sous images et le serveur les refusait au MIME. Ne pas
confondre files/create_backend et arrivée d'une pièce. Sur6e132cc1c5, PNG accepté70
bytes exacts puis XLSX valide1387bytes sélectionné/transmis exact et refusé :0/1/0,
4.23s validation-jhkl00b3ROUGE/nettoyée. Avant, refus de sous-module et rouge d'oracle
zéro-fabrique conservés ; l'ancienne UI consultait une fabrique refusante pour ses
métadonnées, pas un modèle. Aucun appel payé.

Matrice53ef9d1234,11cas indépendants1/0/0, validation-s_hljiyjVERT/nettoyée : TXT/MD,
CSV, PDF, DOCX/ODT, PPTX, XLSM/XLS/XLSB/ODS confirment le même REFUS. Ce n'est pas une
réception verte ni une promesse de parseur/hint. Rapport03/proofs1ab83f7a05. Le PNG
était reçu, les12types non-images étaient refusés. Traces source/corps/réponse/boîte/
persistance conservées ; effet gate_level partiel avéré, pas zéro effet global.

Opaque291e27cd64 : premier contrat candidat attachments distinct d'images, vrai HTTP
acceptait la demande mais ignorait ce champ, aucun handle/bytes :0/1/0,2.84s,
validation-dx77asc5ROUGE/nettoyée. Preuves dfd782faa2 et rapport04. Garder ce rouge.

**Cadrage corrigé par Lucie** : PJ acceptée directement dans le workspace de tâche,
référence + chemin relatif utilisable par les outils autorisés. AUCUN backend ni
copie préalable depuis un stockage invisible pour travailler dessus. Copie/import
ultérieurs sont OPTIONNELS, hors critère de réception. Staging est un détail interne.

Candidat privé be2488a7b7 : fichiers réels dans workspace pieces/id/file-nom, index
scope/hash seulement dans état de tâche ;7/0/0,2.41s, validation-at70ziogVERT/nettoyée.
Opaque exact après backend close/open, vrai read_file autorisé pour UTF8, occurrences
identiques distinctes, autre tâche, interruption avant publication, corruption,
bornes de fixture/traversal/symlink. Ancien cadrage caché b0 NON JOUÉ et supersédé ;
rouges a58(1/6/0) et harnais de session8e(0/1/0) conservés. Rapport05. Ce candidat
était cfg(test), pas une route activée ; il a ensuite été RÉEMPLOYÉ en produit.

### Tête produit de développement à retenir

**7efb068cd529ebd5e8a229ee0068f06bfae85976**, branche
`cx-archi-attachment-product-dev-04dec-r1`, WT PC
`/home/lucied/git_workspaces/archi/04-12-2026-attachment-product-dev`.
Un SEUL composant de stockage utilisé par produit et tests. TaskThread sépare images
et attachments, route transmet le champ, fichier directement dans workspace, reçu
handle/path et texte de demande donnant le chemin. MIME est déclaré, pas vérifié.
Générique **désactivé par défaut** ; seul le constructeur d'hôte explicite
with_task_attachment_reception(max_bytes) l'active. Hôtes de test4096bytes/UNE pièce,
mixte refusé. Pas de CLI/env/default quota/TTL/purge choisi ; valeurs de production,
borne HTTP globale et politique mixte restent à décider avant activation publique.

Discriminant vrai sélecteur PNG+XLSX+noteUTF8 :1/0/0,7.99s,
validation-39kyu8glVERT/nettoyée. Vraie route→workspace→receipt/path, contexte du pas2
composé depuis la mailbox, close/open réel avec session, mêmes octets ; vrai outil
read_file gardé lit la note. Pas d'injection de destination par juge, import ou
modèle. La disponibilité au contexte suivant n'est pas une preuve d'adoption par LLM.

Complément9/1/0,17.21s, validation-wdxg3f6kROUGE/nettoyée : les7contrôles stockage,
refus de vraie route et mailbox tardif verts ; cas HTTPopaque cherchait les bytes
sous dossier d'ÉTAT de tâche et non workspace. Sa racine/bytes n'avaient pas été
capturés avant cleanup ; ne pas l'innocenter rétrospectivement. F9 NON LANCÉ à cause
de l'arrêt au premier rouge ; autres filtres ACK/ancre n'ont pas correspondu à des
tests sur cette base, donc PAS verts prêtés. Rapport06/proofs42fc1cb2fc.

Reprise autorisée de l'oracle SEUL :
**3aa5b508aa74d9b440b2a2c3ee4ea045d6143944**, branche
`cx-archi-attachment-http-oracle-04dec-r1`, preuves **e9b86e863e53a58f8c3c25d08aec94729e185813**.
1/0/0,1.51s, validation-iwa_aij2VERT/nettoyée. Workspace réel de cette invocation
capturé,34bytes NUL/nonUTF8 au path reçu comparés avant et après close/open, même
receipt/handle/path/hash. Audit7772entrées hors docs/oracle mode/type/OID==7ef,0écart.
Aucun runtime changé pour verdir l'oracle. Le vert IDE et vieux rouges restent
séparés ; aucune somme factice de verdicts ni qualification F9 globale déduite.

## Dernier travail : accords pour ED, sans deuxième raccord

Accord94b4a03588 (rapport07) sur composition ED isolée d866587893, qui compose3aa,
producteur local d'indice3bf6acd988 et TTYdocuments22cc3a4795. Point approuvé : au bord
Agent::run→llm.generate APRÈS rafraîchissement et choix EFFECTIFS de cet appel,
initial ET retry, None/Function compris. Pas frontier_message ni catalogue brut.
Indice éphémère, non ajouté comme autorisation persistée, aucune action automatique.
Réserve RO : ajoutes peut conserver d'anciens ToolDef absents de frais ; ED doit
éprouver révocation/collision et garde réelle, pas créer une seconde politique hint.

Dernier accord **4b82d2c8e209e877c384c8b01f7627bd7efcf935** (rapport08) : patch DOC
ED **0ce49d1f4d612d705447fa9fd375cde8394acbcb**, base du témoin
**f2751b54ee45b1a61fe1c7003a6f51396bd4d682**. Revue RO et git apply --check sans appliquer.
Accord borné envoyé directement à ED pour appliquer/qualifier sur sa composition :
locate sans création, open_readonly exige racines existantes non liens, ReadOnlyStore
masque put/rollback, load/resolve réemploient UNE résolution scope/handle/path/borne/
liens/taille/hash et rendent Reference validée+bytes exacts. Absence=>erreur sansétat.
Droits Source/RootPolicy/rôle préalables restent chez l'adaptateur ; snapshot validé
au resolve, pas un verrou immuable. Revalidation à l'usage requise. Aucun patch de
Store/hook Archi après cet accord, aucun test natif exécuté pour cette RO. ED garde
application, rouge f275/proof9beaf1441e et verdict suivant. Son état ultérieur est à
relire dans SA passation ; ne pas l'inventer depuis le dernier accord.

### Propriétaires / verrous à préserver

| Partie | Porteur et limite à la pause |
|---|---|
| Récepteur/workspace/Store, ide/TaskThread | Archi7ef figé. Aucun verrou d'édition actif ; coordonner avant changement partagé. |
| Oracle opaque | Archi3aa figé ; pas besoin de le rejouer pour relire son verdict. |
| Hook/propagation/format_hint* et catalogue conseil | ED seul : agent/chat/glue daemon_host/chat selon accord07, composition isolée. Aucun second hook Archi. |
| Source FileSource octets et refus texte | CP.49917qualifié annoncé par CP ; son intégration est distincte, ne pas relire String lossy comme bytes. |
| Sonde/lecteurs/worker documents | TTY22cc. Bibliothèque disponible≠outil réellement offert. Pas de modèle pour parser. |
| Source d'appel backend | TTYb046625838, base0814c0fb7d : extraction unique file_source_for_call(prepared) relue RO, prioritéCALL_VIEW/WRITABLE_VIEW/source et .ok()+fallback conservés. Ne prouve pas fail-closed sur vue absente. Capturer Source sur thread d'appel AVANT worker/TLS. ED garde exposition/catalogue/dispatch coordonnés avec TTY. |
| Nav, film et scénarios de démo | Banc. Ne pas éditer/rejouer en parallèle. Pas de troisième essai payé déduit des preuves. |

Aucun agent auxiliaire lancé par Archi, aucune commande produit encore active connue.
Les derniers contrôles se sont terminés et les scopes ont été nettoyés. Aucun verrou
réservé pour une édition en cours ; les pins/proofs restent figés, pas des fichiers à
écraser. À la pause, relevé de processus sous les worktrees Archi (ancêtres de l'audit
exclus) =[] ; aucun script de projet Archi retrouvé par le relevé de commandes.

## Tickets / WIP / blocages réels

- Ticket principal Banc ci-dessus reste ouvert : réception/qualification/intégration,
  accès structuré et hints restent distincts. Aucune tête de ces lots n'est annoncée
  atterrie par ce rapport. Il faut relire queue/log/landed+ascendance À LA REPRISE,
  sans mutation de file et selon autorité du pousseur. Rien de cela n'a été touché
  pour la pause.
- Quota UI : docs/banc/tickets/2026-12-04-le-fil-concession-ne-montre-pas-l-arret-sur-quota.md,
  source763 et preuves18/F9 disponibles, fermeture non déduite.
- Fil initial vide : ticket2026-12-03-le-fil-ouvert-tot-ne-montre-pas-la-lecture-deleguee.md,
  source5d67a7fc4da07a6e299694324d710e767b67821d/proofs367ca951bb8de8f3ebd4fce98999b1a648290e07,
 4NAV+11contrôles verts historiques, pas F9 global prêté, intégration à vérifier.
- B2/live/routage, board391, filtres664 et colonnes/hybride665 : lots historiques
  dans l'inventaire ci-dessous, pas nouvelles éditions. Le board métier déclaré
  reste une CIBLE (c786), pas une migration implicite des Markdown. Ne pas transformer
  les prototypes ou les13specs d'acteurs en fonctionnalités déjà livrées.
- Enfant Ruche persistant, arrêt physique de Scope et transactions multi-supports
  ne sont pas prouvés par ces recettes. Scope.admission≠annulation physique.
- **Aucun WIP code/docs sale ou non poussé constaté** parmi les worktrees Archi.
  Les preuves, targets, audits privés et sauvegardes personnelles restent volontairement
  hors Git. Ne rien supprimer et ne pas les publier. Aucun travail d'autrui sauvegardé
  en commit ; l'historique déjà publié a seulement été vérifié.

## Première action utile pour Claude, après levée explicite de pause

1. Lire docs/README.md, règles/procédure du dépôt et ce rapport, puis sections
   Reprendre des rapports06–08/ticket. Vérifier les SHA/état des WTs, pas de checkout
   ou commit dans /home/lucied/git_workspaces/rag3db. Pas de worktree supprimé.
2. Recouper en RO les passations ED/TTY/CP/Banc : tête appliquée readonly/hook d'ED,
   témoin réel f275, lecteur workspace et facteur de Source TTY/points catalogue ED.
   Une composition ED EXISTE : ne pas en fabriquer une seconde. L'accord4b est une
   revue, pas une qualification du futur delta appliqué.
3. Choisir avec orchestration le premier blocage encore disponible, préserver tous
   les rouges. Si objectif qualification récepteur,7ef+oracle3aa sont les ancrages ;
   global/F9 et contrôles ACK/ancre exacts restent à faire sur tête choisie après
   nouvel accord de travail. Ne pas rejouer le vert IDE pour simple lecture de statut.
4. Toute passe native va sous poste CPU avec target unique et lib épinglée ci-dessous,
   confineur commun, délai et -j8 (jamais nproc), source poussée/propre. Lire premier
   rouge avant tout rejeu. Aucun fournisseur, fixture réelle, service ou opération
   réservée à Lucie déduit d'un accord de code ou de la date du5.

Target unique PC à CONSERVER, pas à publier :
`/home/lucied/.cache/rag3weaver-build/archi-witness-close-02dec-target`.
SDK utilisé :
`rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.
Commandes passées et exactes dans les capsules ci-dessous ; pas de relance aujourd'hui.

## Preuves locales à conserver, non publiées dans Git

Les chemins suivants sont sur PC seulement. Hash = SHA256 du fichier manifest.sha256
relu pour la pause ; les rehashs complets ont été faits lors des livraisons, pas un
nouveau test ou une nouvelle archive pendant la pause.

| Capsule PC absolue | SHA256 du manifeste |
|---|---|
| `/home/lucied/.cache/rag3weaver-build/archi-task-terminal-quota-proofs-v1` | `a1cdd485f7a9e2c85e3ff2497b379735577900a45a162bf055e0e341ae288968` |
| `/home/lucied/.cache/rag3weaver-build/archi-attachment-reception-proofs-v1` | `9aa28518e4978eb63b8cd9e33cbfb6c82d94ea1583159d78ca4605aa5b5b44b0` |
| `/home/lucied/.cache/rag3weaver-build/archi-attachment-opaque-first-proofs-v1` | `571fd9bc5f542f2aa0e209f7d0bdfe87adc43e4d780b81653e794d646ed14cb9` |
| `/home/lucied/.cache/rag3weaver-build/archi-attachment-private-store-proofs-v1` | `cf576a36e70a1fe4820c3288e8527b913b9754b641857a324a76e6b06b894547` |
| `/home/lucied/.cache/rag3weaver-build/archi-attachment-product-dev-proofs-v1` | `66ff7db0bf55c0d5f6754b2b6d9b4c0a97f75cdf67bd768b1660713a20c32456` |
| `/home/lucied/.cache/rag3weaver-build/archi-attachment-http-oracle-proofs-v1` | `00cd133c238ed708431098372b19d2464e72cb96ac625115bad9300d7f92576d` |
| `/home/lucied/.cache/rag3weaver-build/archi-backend-model-binding-proofs-v1` | `manifeste non trouvé` |
| `/home/lucied/.cache/rag3weaver-build/archi-concession-stream-controls-proofs-v1` | `manifeste non trouvé` |
| `/home/lucied/.cache/rag3weaver-build/archi-task-thread-initial-proofs-v1` | `manifeste non trouvé` |

Conserver aussi les journaux/scripts individuels R/archi-attachment-*, R/archi-task-*,
les dossiers validations référencés dans les rapports et la sauvegarde privée
historique R/archi-sauvegarde-tablette-20261203 si présente. Pas de copie nouvelle vers
la tablette. Ne pas publier vidéos/targets, .env, identifiants, données utilisateur
ou contenu des archives privées. Les preuves synthétiques sont déjà conservées sur
PC ; aucune copie unique de code/docs récente non poussée n'a été trouvée.

## Inventaire vérifié avant écriture de cette passation

Audit privé : `/home/lucied/.cache/rag3weaver-build/archi-passation-20261204/pause-audit.json`
et historical-head-audit.json.38worktrees Archi étaient propres ;25branches nommées
avaient HEAD exactement égal au SHA distant.13snapshots détachés propres sont
accessibles dans des branches distantes :12trouvés dans cx-archi-* et l'ancien
7a95e644d8181030a5d77cfbb8a962c9eda7a043 dans refs/heads/report-fresh-install.
Ce dernier n'a PAS été republié par Archi. Le nouveau WT de passation s'ajoute à cet
inventaire ; son SHA distant est vérifié après son commit final. Aucune source sale,
action de file, suppression de fichier personnel ou branche distante.

Les lignes détachées sont des snapshots historiques conservés, pas des branches de
reprise à rebâtir ou des changements à pousser. Les branches récentes sont explicites.

| Chemin PC absolu | Branche ou snapshot | HEAD vérifié |
|---|---|---|
| `/home/lucied/git_workspaces/archi/01-12-2026-g0` | `détaché — historique propre` | `8deb1083db7e65d65fb5b5f5cbb5e8043a2a526b` |
| `/home/lucied/git_workspaces/archi/02-12-2026-b2-contract` | `détaché — historique propre` | `fe73f991e8f2d2a56c574866b8beb082d7c92075` |
| `/home/lucied/git_workspaces/archi/02-12-2026-witness-diagnostic` | `cx-archi-witness-close-02dec-r2` | `4e634b1a2e39050a492414b7e1f0bc14ae8b84c6` |
| `/home/lucied/git_workspaces/archi/03-12-2026-b2-runtime` | `détaché — historique propre` | `e80c6314ee75dee23032fb491e20fad9e6cc20b9` |
| `/home/lucied/git_workspaces/archi/03-12-2026-backend-model-binding` | `cx-archi-backend-model-binding-ro-03dec-r1` | `b8f4d5c16cb8672fbe34cd3821476f16a188e82f` |
| `/home/lucied/git_workspaces/archi/03-12-2026-backend-model-binding-impl` | `cx-archi-backend-model-binding-03dec-r1` | `f6d002128756e30eeab13d277e4453e6b6f4eda5` |
| `/home/lucied/git_workspaces/archi/03-12-2026-backend-model-binding-proofs` | `cx-archi-backend-model-binding-proofs-03dec-r1` | `525b4d914adf1c600142515edb1a3e65e1babd56` |
| `/home/lucied/git_workspaces/archi/03-12-2026-card-ack` | `détaché — historique propre` | `edab01db216fd2511e4cd92cd1de8a463f8b725f` |
| `/home/lucied/git_workspaces/archi/03-12-2026-concession-first-offline` | `cx-archi-concession-first-offline-03dec-r1` | `2f9e0af197df9cf3a15a2a7c49b9b1d7bbbb8864` |
| `/home/lucied/git_workspaces/archi/03-12-2026-concession-stream-controls` | `cx-archi-concession-stream-controls-03dec-r1` | `90de893bdfd6385cde67f51b92d92e5c9607504a` |
| `/home/lucied/git_workspaces/archi/03-12-2026-concession-stream-controls-proofs` | `cx-archi-concession-stream-controls-proofs-03dec-r1` | `23f0cb35fec778d89bcf7b7c2bb071ff62b245cd` |
| `/home/lucied/git_workspaces/archi/03-12-2026-delegation-live` | `détaché — historique propre` | `1dbbf644b13777652015a98ed331171a2dc20809` |
| `/home/lucied/git_workspaces/archi/03-12-2026-delegation-routing` | `détaché — historique propre` | `46ffa64e04b260da9f03987d5f60973cd951e9cc` |
| `/home/lucied/git_workspaces/archi/03-12-2026-task-thread-bootstrap` | `cx-archi-task-thread-bootstrap-03dec-r1` | `367ca951bb8de8f3ebd4fce98999b1a648290e07` |
| `/home/lucied/git_workspaces/archi/03-12-2026-ticket-board-search` | `détaché — historique propre` | `66543032dff640a0a4a8bb8c44a0477e4aef746a` |
| `/home/lucied/git_workspaces/archi/03-12-2026-ticket-filters` | `détaché — historique propre` | `664f5b998c9c271177e99900205fc7f3c4649f9d` |
| `/home/lucied/git_workspaces/archi/03-12-2026-ticket-model-architecture` | `cx-archi-reprise-pc-03dec-r1` | `c793df41fdd164c3c7f2f08334bbf2dbfb32dd26` |
| `/home/lucied/git_workspaces/archi/03-12-2026-ticket-tools` | `détaché — historique propre` | `391aa573efacf094cc6c687de81c4cf67cad2797` |
| `/home/lucied/git_workspaces/archi/03-12-2026-witness-owner` | `détaché — historique propre` | `f8b31dab7a8fc9ec9f509655a23dfe5e67c3b13a` |
| `/home/lucied/git_workspaces/archi/03-12-2026-witness-return` | `détaché — historique propre` | `9b8ded4be26d29cfb83190ee4a9b4309fa9195e4` |
| `/home/lucied/git_workspaces/archi/04-12-2026-attachment-http-oracle` | `cx-archi-attachment-http-oracle-04dec-r1` | `3aa5b508aa74d9b440b2a2c3ee4ea045d6143944` |
| `/home/lucied/git_workspaces/archi/04-12-2026-attachment-http-oracle-proofs` | `cx-archi-attachment-http-oracle-proofs-04dec-r1` | `e9b86e863e53a58f8c3c25d08aec94729e185813` |
| `/home/lucied/git_workspaces/archi/04-12-2026-attachment-matrix` | `cx-archi-attachment-matrix-04dec-r1` | `53ef9d123419c1998ac553e1183d7c120f9ce6f0` |
| `/home/lucied/git_workspaces/archi/04-12-2026-attachment-occurrence-contract` | `cx-archi-attachment-occurrence-contract-04dec-r1` | `5c3a6b6efde3fd35dbf90e75bfcfbf4613e81274` |
| `/home/lucied/git_workspaces/archi/04-12-2026-attachment-opaque-contract` | `cx-archi-attachment-opaque-contract-04dec-r1` | `291e27cd640db0d1b90528cf5ef1f6c8689ec448` |
| `/home/lucied/git_workspaces/archi/04-12-2026-attachment-opaque-proofs` | `cx-archi-attachment-opaque-proofs-04dec-r1` | `dfd782faa2a34ad1a50c187e29ab8541493654e8` |
| `/home/lucied/git_workspaces/archi/04-12-2026-attachment-private-store` | `cx-archi-attachment-private-store-04dec-r1` | `be2488a7b7d3b0981bca861f893878af557ef023` |
| `/home/lucied/git_workspaces/archi/04-12-2026-attachment-private-store-proofs` | `cx-archi-attachment-private-store-proofs-04dec-r1` | `3c9fd2be3e23c68997cef695173df79aa3e22042` |
| `/home/lucied/git_workspaces/archi/04-12-2026-attachment-product-dev` | `cx-archi-attachment-product-dev-04dec-r1` | `7efb068cd529ebd5e8a229ee0068f06bfae85976` |
| `/home/lucied/git_workspaces/archi/04-12-2026-attachment-product-dev-proofs` | `cx-archi-attachment-product-dev-proofs-04dec-r1` | `42fc1cb2fc25aaacca995c892adcfa67b6e8dbec` |
| `/home/lucied/git_workspaces/archi/04-12-2026-attachment-reception-proofs` | `cx-archi-attachment-reception-proofs-04dec-r1` | `1ab83f7a0542a416db801b6eacdc5450ed3f8be8` |
| `/home/lucied/git_workspaces/archi/04-12-2026-attachment-reception-witness` | `cx-archi-attachment-reception-witness-04dec-r1` | `6e132cc1c531d49ff267b66d45f9d2d8dad59d1c` |
| `/home/lucied/git_workspaces/archi/04-12-2026-format-hint-injection-agreement` | `cx-archi-format-hint-injection-agreement-04dec-r1` | `94b4a035884ef2afb4ab6ed52b8b58165f322533` |
| `/home/lucied/git_workspaces/archi/04-12-2026-store-readonly-review` | `cx-archi-store-readonly-review-04dec-r1` | `4b82d2c8e209e877c384c8b01f7627bd7efcf935` |
| `/home/lucied/git_workspaces/archi/04-12-2026-task-terminal-quota` | `cx-archi-task-terminal-quota-04dec-r1` | `7631cc46d02b14da954de5c9e41680818863e97b` |
| `/home/lucied/git_workspaces/archi/04-12-2026-task-terminal-quota-proofs` | `cx-archi-task-terminal-quota-proofs-04dec-r1` | `e37fa3d0974df398d5b5ddab15cc3967587fbd78` |
| `/home/lucied/git_workspaces/archi/21-11-2026-passes-v1` | `détaché — historique propre` | `f504e2b62a1e6ed98c53a34fe24f0d00f7c9d2fe` |
| `/home/lucied/git_workspaces/archi/22-11-2026-passes-3` | `détaché — historique propre` | `7a95e644d8181030a5d77cfbb8a962c9eda7a043` |

## État final attendu

Rapport et lien du ticket seuls changent dans la branche de passation. Vérifier
HEAD distant exact et arbre propre avant l'accusé final. Aucun nouveau travail après
cet accusé ; ne reprendre qu'à instruction explicite. Tous les autres WTs restent
sur leurs branches/SHA et leurs preuves en place.
