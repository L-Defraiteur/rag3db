# Chercher dans l’index d’un dépôt attaché depuis la tâche du dossier parent

- **État** : ouvert
- **Famille** : produit
- **Gravité** : bloquant pour travailler sur plusieurs dépôts depuis un même terminal
- **Atteignable en service** : oui, TTY personnel sur la tablette
- **Touche rag3weaver** : oui, catalogue d’outils présenté à la tâche et routage des recherches
- **Pour** : atelier, recherche et TTY
- **Signalé par** : Lucie, essai du 4 décembre

La tâche du dossier parent voit le dépôt attaché sur release. L’hôte a publié le succès du premier index. Le modèle rapporte une recherche infructueuse depuis le parent puis conseille de changer de dossier. Le manifeste privé du backend parent expose search_code via search_workspace.mmd, ainsi que list_worktrees et show_progress. Le gabarit atelier possède déjà une recherche avec context.target de type backend. Un identifiant de backend et un nom de vue ont des sens différents. Vérifier la définition effectivement offerte au modèle et le résultat de l’appel avant d’attribuer tous les refus au routage.

**Témoin à écrire.** Lancer une vraie tâche dans un parent non indexé. Attacher deux dépôts autorisés, chacun avec un identifiant unique dans le code. Lister les cibles, interroger explicitement la première avec les outils proposés et ouvrir le passage trouvé. Vérifier le dépôt, le chemin, la ligne et l’absence du témoin de l’autre dépôt. Refuser une cible étrangère. Aucun balayage du parent, aucune réindexation, aucun changement de dossier ou de session. Réutiliser le contrat de cible déjà disponible.

## Handles de recherche détenus par la tâche

Lucie veut que l’agent puisse demander depuis le dossier parent « indexe server », puis chercher dans server au tour suivant avec les outils de la même conversation. L’identité de la cible renvoyée par l’hôte doit suffire, même si plusieurs dépôts portent le même nom. Le modèle ne devrait avoir à reconstruire ni un chemin de manifeste, ni un nom de vue.

- **Acquisition automatique.** Dès que l’hôte accepte une demande d’indexation de cette tâche, il lui rattache un handle de la cible et le rend dans le reçu. La répétition de la demande retrouve le même handle pour la même cible et la même vue. Le handle permet de suivre le travail pendant l’indexation. Une recherche indique ce qui est effectivement disponible pour cette cible. Un échec du premier index reste visible.
- **Inventaire.** Un outil agent liste les handles détenus par la tâche avec le dépôt, le worktree ou la branche, la vue et l’état connu. Au tour suivant, y compris après réouverture de la même tâche, une recherche peut recevoir ce handle explicitement. Les passages rendus conservent leur provenance.
- **Découverte puis acquisition.** Un outil agent recherche dans le catalogue des cibles découvrables par cette tâche et peut limiter les résultats à celles qu’elle ne détient pas. Il recherche leurs métadonnées. Consulter les résultats ne lit pas le code des dépôts, n’ajoute aucun handle et ne lance aucune indexation. Une cible visible au catalogue peut être fermée à la tâche. Dans ce cas, le résultat fournit un libellé et une référence de catalogue utilisable pour proposer son ouverture à l’utilisatrice. Aucun extrait du contenu protégé ne figure dans les résultats. Si la tâche dispose déjà du droit nécessaire, elle peut acquérir le handle directement. Sinon, l’ouverture passe par une demande d’accord ciblée sur cette cible et cette tâche. L’hôte vérifie l’accord effectif avant de délivrer le handle et vérifie les droits à chaque usage, y compris après révocation. Un refus ou une demande en attente laisse l’inventaire et l’index inchangés.
- **Composition.** Examiner le routage existant context.target de l’atelier et les vues déjà associées aux tâches avant d’introduire un registre. Le handle doit désigner une cible vérifiée, sans dupliquer l’index ni confondre deux worktrees. Le nom des outils reste libre.

**Recette.** Depuis un parent sans index, la tâche demande l’index de A. Vérifier le handle dans le reçu et dans son inventaire, puis une recherche réelle et l’ouverture du passage à la bonne ligne après publication. B est déjà indexé, autorisé et absent de l’inventaire. Le découvrir sans changer l’inventaire, l’acquérir et y retrouver son marqueur sans réindexation. Rejouer l’acquisition et rouvrir la tâche sans doublon. Ajouter C, visible dans le catalogue du projet mais sans droit d’ouverture. La tâche la trouve, peut proposer de l’ouvrir et ne peut pas chercher dans son code. Vérifier séparément la demande en attente, le refus et l’accord explicite : seul l’accord permet de tenir C puis d’y lire le passage attendu. Une cible hors du périmètre visible du catalogue ne doit pas apparaître. Un handle copié depuis une autre tâche ou révoqué ne doit donner aucun accès indu. Tester avec deux cibles homonymes. Ce contrat reste à implémenter et à qualifier.

## Identifier la cible avant de proposer son ouverture

La découverte et la liste des handles rendent la même identité de catalogue. Pour une cible Git, présenter les métadonnées connues et visibles dès le premier résultat : identité du dépôt distant (hôte et chemin de projet, par exemple git.example/org/server), branche ou HEAD détachée, commit observé et libellé de worktree si utile pour lever une ambiguïté. Distinguer le commit observé du commit indexé quand les deux sont connus. Un dépôt Git local peut ne pas avoir de distant. Une donnée inconnue reste inconnue. Une cible hors Git conserve son type et son libellé sans champs Git obligatoires.

Se servir des métadonnées publiées au catalogue, sans ouvrir la cible, faire de fetch ni inspecter ses fichiers à la demande de découverte. Ne rendre ni URL de transport brute, ni identifiants de connexion, paramètres secrets ou chemins privés non publiés.

Compléter la recette avec deux dépôts nommés server de propriétaires différents, deux worktrees du même dépôt, un dépôt local sans distant en HEAD détachée et une cible documentaire hors Git. L’agent doit pouvoir désigner sans ambiguïté la cible de la demande d’accord dès la liste. Aucun de ces résultats ne doit accorder l'accès au contenu.

## Reçu immédiat pour deux dépôts homonymes

Dans une même liste de cibles, conserver le nom déjà attribué à la première occurrence. Quand une seconde racine distincte se présente sous le même nom, lui attribuer un libellé libre et lisible, par exemple server (1), puis server (2) si nécessaire. Créer une entrée distincte pour cette racine. Aucune copie du dépôt ou de son index pour résoudre un conflit de libellés. Rattacher la même racine et la même vue retrouve leur cible et leur libellé, y compris après réouverture.

Dès l’acceptation, le résultat de l’outil donne directement à l’agent le libellé attribué, le handle exploitable par la tâche, les métadonnées Git visibles si applicables et l’état effectif de l’indexation. Une indexation acceptée et encore en attente peut ainsi être annoncée « B/server sera indexé sous server (1) ». Si l’index existe déjà, si une autorisation est attendue ou si le lancement a échoué, le reçu dit cet état. La recherche doit accepter le handle rendu tel quel, sans que le modèle recompose l’identifiant à partir du suffixe.

Compléter le témoin homonyme avec un contrôle des deux reçus avant la première recherche. Vérifier la stabilité du premier libellé et du second après une nouvelle attache et après réouverture, ainsi que la correspondance de chaque handle avec le passage de sa propre cible.

## Diagnostic Recherche — premier vert borné, juge strict à jouer

Branche personnelle recherche/attached-repository-routing-04dec-r1, PC seulement.
Le premier passage464738ce67 trouve et ouvre A depuis la vraie tâche du parent,
mais les reçus révèlent B faussement déclaré déjà attaché et inventaireAseul.
Ce vert ne prouve pas deux cibles. Juge minimal renforcé avant correctif :
inventaire effectif2contextes/2chemins/2ids sur deux racines homonymes.
Arrêt au premier rouge ; runtime et branche d'orchestration non modifiés.
Recette Git/découverte sans droit d'ouverture conservée, non qualifiée par ce
passage. Rapport docs/recherche/04-12-2026/01-diagnostic-cibles-attachees.md.

## Premier rouge minimal acquis par Recherche, PC seulement

Sur fdf5cca887fa0aac83ae4388d77b74fe832bc6a3 :0/1/0,rc101,
[check: two-distinct-attached-targets]1au lieu de2. Le faux modèle d'une vraie
tâche voit un seul dépôt malgré deux racines git homonymes. Le reçu B dit déjà
attaché et list_worktrees renvoie Aseul. name_of_tree utilise le basename,
attach_with réutilise le manifeste existant sans contrôle de la seconde racine.
Aucun correctif runtime/shared ni modification de la branche orchestration.
Arrêt au premier rouge ; pas de variante parent, pas de relance après rouge.

Le premier1/0/0 sur464738 prouvait seulement le catalogue/routage/recherche
indexée/lecture de A et refus d'une cible inconnue ; son juge n'exigeait pas
l'inventaire2 et ce vert ne qualifie pas deux cibles. Tous bruts conservés sur
PC recherche/attached-routing-04dec-{first-01,strict-02}/, hashes et limites
au rapport docs/recherche/04-12-2026/01-diagnostic-cibles-attachees.md.
Poignées détenues, accord avant accès d'une cible visible, révocation, reprise
et métadonnées Git publiables restent NON QUALIFIÉS. Contrats da4022/ff14
conservés, pas remplacés par l'inventaire global actuel.

## Correctif d'identité repris après la preuve rouge — 4 décembre

Recherche porte la résolution par racine canonique (pas par dépôt Git commun ni basename),
la réservation d'un emplacement libre, les appelants index/autorisation et le reçu immédiat.
Archi réserve le destinataire du verdict et sa notification ; son raccord 99aed72be9
n'est pas composé automatiquement dans ce lot. La preuve stricte 6ec3fc058f reste conservée.
La précision Lucie 6a889acb35 s'applique : deux racines homonymes reçoivent des libellés
humains distincts et une référence exacte directement exploitable, avec état effectif
et Git visible. Une seconde attache ou réouverture conserve référence et libellé.
Aucune copie de dépôt ou d'index pour résoudre un conflit de noms. Les manifestes et index
antérieurs restent en place. La marque d'écriture appartient à l'inscription exacte,
jamais à la seule basename. Le contexte backend existant reste distinct du futur handle
détenu et révocable par tâche : ce correctif ne livre pas le contrat complet.
Témoins à compléter AVANT implémentation : reçus A/B/stabilité, deux recherches et lectures
réelles après accord sur fixtures privées, racines Git liées distinctes, ancien manifeste
personnalisé préservé, collision sans transfert de marque et référence répétée stable.
Métadonnées Git : publier identité distante sans credentials/query/fragment, HEAD connu
et branche/détachée ; ne pas faire de fetch ni promettre un catalogue pur déjà livré.
Arrêt au premier nouveau rouge, même si ce rouge est de compilation. Aucun accès utilisateur,
fournisseur réel, registre de handles complet ou déploiement.

### Arrêt de Recherche au premier nouveau rouge, 4 décembre

**Bloquant, ouvert.** Correctif candidat b5b19ed340 publié ; compilation ciblée
réussie, mais 0/1/0 rc101 en4.44s sur le harnais de réouverture : close(None)
est correctement refusé par l'API exigeant une session. Premier reçu A vu,
réattache A stable ; B/réouverture/recherches A+B et quatre autres juges NON
atteints. Aucun fix/rejeu/dépôt après rouge. Détail et reprise dans
`docs/recherche/04-12-2026/01-diagnostic-cibles-attachees.md`, section
« Correctif et arrêt au premier nouveau rouge ». Preuves PC fixed-03,
manifest98225ae46ce25b2ac160a23b0195eb7528aeb6bd4254e5b4db453bd2daa50ef4.
La future correction du harnais doit créer une vraie session fixture et la
transmettre au close, sans retirer le contrôle de session. Contrat complet
handles et raccord Archi toujours distincts, aucun vert transféré.

### Reprise bornée du harnais après revue de 331608447e

Reprise autorisée : ouvrir une session fixture via open_session puis fournir
Some(&session) à close. Aucun contrôle produit retiré, aucun autre changement
runtime. Publier cette correction avant une seule exécution de l'exact existant
sur tête propre exacte, même poste CPU32G/j8/SDK2589/target-recherche/garde,
timeout900. Nouveaux journaux PC distincts ; arrêt au premier nouveau rouge,
pas de reprise des quatre autres exacts dans cette autorisation. Aucun accès
utilisateur/Sairen, fournisseur ou déploiement.

### Harnais corrigé et un exact qualifié — 4 décembre

Source f11d4c9a47f48b3ccbf5d4b415b969c81c5e462c publiée avant essai ;
seulement session fixture ouverte et transmise à close, produit inchangé.
Un exact réellement joué : **1/0/0**, rc0,12.72s. Reçus A/B distincts,
réattache/réouverture stables, manifestes inchangés, deux recherches indexed
et lectures des bons marqueurs dans une vraie tâche après accords fixture,
cible étrangère refusée. Aucun autre exact ni passe générale.
Preuves PC attached-routing-session-04, 10f/1436143B, manifest
`dcadbbc81ee81d669921a16861eeed9db5e52b49ee129f255a8299276da2ccef`,
réempreintées ; rouges antérieurs gardés. Rapport même fichier, section
« Reprise autorisée du seul harnais : exact vert ».
Ticket toujours ouvert : juges purs restants et qualification du correctif
complet **bloquants pour livraison** ; registre de handles et raccord Archi
distincts. Aucun dépôt, aucun déploiement, poste rendu. Pas de nouvelle
exécution dans cette reprise bornée.

### Revue et quatre juges manquants — 4 décembre

Sur tête3996612449 propre, source Rust identique à f11, ELF même SHA vérifié
sous poste : quatre exacts existants joués une fois chacun, **4/0/0,rc0**.
Ancien manifeste/marque, readers+lien pendant, deux vrais worktrees Git liés,
assainissement des cinq distants synthétiques existants. Pas de compilation,
rejeu du témoin parent, union Archi, F9, dépôt ou accès utilisateur/Sairen.
Preuves PC attached-routing-pure-05,11f/6031B, manifest
`d9daa466db68c158459bb14e8a629d925083a5e890f96f03815cde7f05de6261`.

**Bloquant P2 avant livraison :** revue statique b5b19ed340, public_remote
worktrees.rs34, transport SCP sans utilisateur (`git.example:org/server.git`).
Url::parse admet git.example comme schéma, puis le retour None anticipé empêche
le repli SCP. L'identité distante connue disparaît du reçu. Le manuel Git
installé confirme l'utilisateur optionnel ; le parser url2.5.8 accepte le
point dans le schéma. Cas absent du juge existant (SCP avec git@ seulement).
Pas de reproduction dynamique ni de fix dans cette reprise ; futur témoin
rouge à publier AVANT correction. Rapport sections « Revue bornée du candidat »
et « Quatre juges restants ». Autres limites non bloquantes dans ce périmètre
borné explicitées ; contrat handles complet et qualification générale restent
ouverts. Aucun vert de la présente reprise ne lève ce point de revue.

### Raccord ED et témoin SCP, préparation avant code

C7 a relayé directement les champs à ED après son rouge e5efa72a38 : aucun
message interfil Recherche nécessaire. Source canonique b5b19ed340,
worktrees.rs::target_receipt : label (m.name attribué, pas basename recalculé),
root (racine canonique réelle), context.target.kind/id (référence exacte),
index (état effectif), git.remote (hôte/projet assaini ou null), git.branch
(branche ou null), git.commit (HEAD observé ou null). git=null hors Git.
Ces champs sont actuellement dans le JSON du texte `Reçu : ...`, PAS encore
dans la carte ui. Le champ manifest de la carte n'est pas la racine source ;
repo est l'id backend, titre n'est pas un discriminant canonique. ED doit
projeter la même identité, sans déduire une racine du manifeste ni inventer
un distant. Le commit connu n'est pas une preuve de commit indexé.
Réserves : Recherche garde résolution/racine/libellé/public_remote/target_receipt
et bloc inscription de attach_with ; ED garde projection carte et témoin DOM ;
Archi garde suiveur/destinataire/verdict, et sa capture avant ouverture.
Évolutions partagées de carte_si_avance à coordonner, aucun diff de ce bloc
ni union dans cette reprise. Ce reçu n'est pas le registre complet de handles.

Reprise autorisée : nouveau juge sur chaîne et dépôt Git TempDir sans réseau,
remote synthétique git.example (domaine réservé), lecture Git locale seulement.
Le juge collecte les deux observations AVANT assertion rouge, garde les
contrôles HTTPS/SCP avec secrets et refus file/local, et vérifie l'absence de
secrets dans les identités rendues. Aucun backend n'est ouvert, aucun index
ni writer créé. Prépublication du témoin, une exécution exacte sous poste,
arrêt au premier rouge ; pas de correctif produit après l'observation.

### SCP sans utilisateur : premier rouge reproduit, arrêt

Prépublication1e5dd2fe735c0954aa1dcdcf768f2b4a27cce67d, puis un exact :
**0/1/0,rc101,0.01s**, compilation réussie. Contrôles HTTPS/SCP avec utilisateur,
secrets synthétiques et refus file/local passent avant le rouge. Dépôt
TempDir, branche/commit locaux, remote git.example sans réseau. Brut commun
avant assertion : direct=null ET receipt.git.remote=null. Aucun backend
ouvert ; assertion chaîne rouge en premier, assertion finale du remote du
reçu non atteinte (valeur déjà capturée). Réserve P2 désormais reproduite.
Aucun correctif/rejeu après rouge ; **bloquant avant livraison**, ouvert.
Preuves PC attached-routing-scp-red-06,10f/765451B, manifest
`b82c2302b07d444ff6a7a255e1795a54d2e0de4e276edea167ca4e9ea6933eea`.
Voir rapport « SCP sans utilisateur : rouge isolé observé » et « Réemploi du
reçu par ED ». C7 a relayé les champs, réserves fichiers consignées ; aucune
union Archi/F9/file/déploiement ni message interfil Recherche supplémentaire.

### Correction SCP et avis précis sur la réservation ED4d3a50ab88

Reprise autorisée du rouge1e5dd2fe73/rapport51a09843ce : uniquement public_remote,
puis exact SCP et contrôles d'assainissement si vert, chacun une fois. Avant
repli, distinguer URI admise, URI explicite interdite, SCP reconnaissable et
chemin local. Sans user@, une autorité DNS pointée est requise ; un alias nu
`custom:org/repo` est ambigu avec un schéma inconnu et reste refusé. Un préfixe
DNS suivi de : et d'un chemin sans // d'autorité est traité comme SCP selon
la grammaire Git, même si Url::parse y voit un schéma opaque. Aucun repli pour
une URI `scheme://`, chemin local/Windows, autorité invalide ou donnée de
contrôle. Schémas non admis, file/local et secrets restent refusés/assainis.
Contrôles prépubliés avant implémentation ; aucun changement carte/suiveur/droits.

Avis à relayer par C7, proposition ED4d3a50ab88 relue : **non bloquant / accord
sur la réservation de carte_si_avance à ED pour signature et construction du
payload de transport uniquement**, avec un champ `identity` contenant
label/root/context.target/git, sans index ni compteurs. Pas de nouveau calcul
Git, pas d'inférence de root depuis manifest/repo/titre, pas d'autorité donnée
par l'affichage. Recherche garde target_receipt/public_remote/résolution,
et la capture UNIQUE initiale dans attach_with partagée entre texte et carte.
ED peut projeter le même objet, pas rappeler target_receipt depuis la carte.
Archi garde suiveur/destinataire/verdict ; aucun de ses blocs réservé à ED.
**Bloquant pour composer le raccord complet :** arrêter ensemble le stockage
et la provenance de l'instantané d'exécution retrouvé par show_progress et
après relecture. Une identité relue dans Git courant ne remplace pas celle de
l'index démarré ; une propriété React seule ne suffit pas à ces parcours.
Aucun champ/stockage nouveau livré ici, aucun accord d'union ou d'intégration.

### SCP corrigé, réserve ciblée levée

Contrôles7a74249b42 prépubliés ; correctifed118b2c7f0c9b2dfe47f4f61cdbd2bbec6f7c11
publié avant essai, uniquement public_remote. Un passage du témoin SCP
**1/0/0**, puis du contrôle d'assainissement à vingt cas **1/0/0** ; rc0.
Chaîne ET reçu du dépôt synthétique rendent git.example/org/server ; pas de
réseau/backend ouvert, secrets exclus/refus file/local/schémas non admis et
formes ambiguës contrôlés. Repli sans user@ borné à l'autorité DNS pointée,
pas aux alias opaques. Rouge scp-red-06 conservé, aucun autre exact/F9/union/
dépôt. Preuves PC scp-fixed-07,11f/764155B, manifeste
`657a80089edd05526f53e95f540ea40cc659322ac8e15113d03a6c93497f012d`.
Réserve P2 SCP levée pour ce périmètre ; qualification générale et contrat
complet toujours ouverts. Avis précis ED4d3a50ab88 ci-dessus et au rapport :
**non bloquant** réserver le transport identity dans carte_si_avance à ED ;
**bloquant pour composition** arrêter l'instantané unique persisté/retrouvé
par show_progress/relecture avec Recherche/Archi. Aucun raccord appliqué.

### Projection canonique pour contrat7edfec1f89 : préparation

Le producteur actuel target_receipt nécessite DaemonHost et lit hote.state
pour index : il ne suffit pas au point lancer_sur à l'ouverture. Extraction
minimale prévue target_identity(manifest,root,id)->Result<Value,String>,
sans état hôte, mêmes label/root/context/git et même public_remote assaini.
Root/id restent ceux de la cible source autorisée validée par l'appelant,
pas une racine devinée depuis cwd/common-dir. Métadonnées Git locales observées
successivement, pas une transaction Git ni une preuve de commit indexé.
Le reçu courant gardera index en déléguant au même producteur d'identité.
Aucun execution_id/timestamp/capture/persistance ajouté par Recherche.

Pour relais C7/Archi : Recherche ne réserve PAS la déclaration d'un module
dans worktrees.rs::tests. Archi peut garder sa déclaration séparée dans son
WT neuf ; aucune composition avec99aed/UI implicite. Recherche réserve le
producteur du haut de worktrees.rs et identity_receipt_tests uniquement.
Archi garde lancer_sur/journal/capture/persistance ; ED garde carte/projection.
Pin réutilisable de projection distincte NON encore livré à cette préparation.

Témoin de contrat écrit avant extraction : exact4champs sans index,
compatibilité avec le reçu complet, racine/id fournis conservés, distant
assaini, Git détaché/local absent/hors Git, instantané non réécrit après
changement de branche, aucun backend ouvert. Première version l'adapte au
producteur complet existant pour observer le manque de projection séparée ;
les juges seront conservés en remplaçant seulement cet adaptateur par la
primitive extraite. Rouge de contrat attendu à préserver avant correction,
puis qualification ciblée et contrôles SCP acquis, aucun F9/fusion/file.

Rouge de contrat pré-extraction ab963f1fe2059a68a4214fa2c56767b8f10fec8b :
0/1/0,rc101,0.01s, attendu sur cinq champs du reçu complet contre quatre
champs requis pour la projection. Observation brute conservée dans
attached-routing-identity-red-08 avant modification produit. Le reçu complet
n'est pas régressé : c'est l'absence de frontière réutilisable séparée qui
est éprouvée. Suite bornée : extraire sans recopier l'algorithme, remplacer
seulement l'adaptateur du témoin, garder ses juges puis SCP/assainissement.

### Projection disponible pour Archi : d433b7aa9c

Produit exact `d433b7aa9cd6b474a5e9b5692c58e7b12898baaa` :
`worktrees.rs::target_identity(manifest,root,id)->Result<Value,String>`
pub(super), sans DaemonHost ni état d'index. Même corps canonique déplacé,
même assainissement SCP, exactement label/root/context/git. target_receipt
réutilise la primitive et ajoute index, compatibilité du reçu préservée.
L'appelant valide root/id de la vraie source ; aucune autorité créée.

Témoin prépubliéab963, rouge attendu0/1/0 sur le reçu complet portant index,
archivé AVANT extraction ; adaptateur ensuite remplacé par la primitive,
juges conservés. Projection1/0/0 +SCP1/0/0 +assainissement20cas1/0/0,
**3/0/0,rc0**, aucun backend ouvert ni index/modèle/réseau de test.
Preuves PC identity-red-08 (10f/764393B,manifest536545cd...2c8766) et
identity-green-09 (12f/764962B,manifest
`50a4ec2b0f764a36e1c473e10ae81d6f66ec9fcd889a594051aefa969746f076`).
Rapport section « Projection canonique indépendante de l'état hôte ».

Pour relais C7 : **non bloquant** point d'appel et déclaration du module
Archi dans worktrees.rs::tests disponibles, non réservée par Recherche.
Recherche garde producteur/identity_receipt_tests ; Archi garde lancer_sur/
journal/persistance, ED carte. Le sous-objet correspond à index_origin.target ;
version/execution_id/observed_at_ms et la capture unique corrélée restent à
Archi. Sans capture valide, origine inconnue ; aucune relecture Git courante
ne vaut origine historique. **Bloquant pour la carte complète :** persistance/
transport/corrélation pas livrés ici. Pas de fusion, file, F9 ou union ; ticket
principal ouvert. Poste rendu, worktree/target et anciennes preuves conservés.
