# Concession à deux agents : préparation et premier incrément exécutable

## Reprendre

Reprise PC : helper produit3bdb inchangé, compatibilité vérifiée par blob identique
avec Archi f6d002128756e30eeab13d277e4453e6b6f4eda5 qualifié chez Archi.
Banc compose seul la liaison gardée et conserve le lancement fournisseur.
Le rouge359d d'ouverture brute reste historique, sans ADC ajouté pour le masquer.
Nouveau contrôle indépendant : [rejeu natif de normalisation](05-rejeu-natif-de-la-normalisation.md),
sourcee275ef81db, cinq contrôles natifs verts dont le schéma documentaire et le mémo des quatorze annonces ; artefacts synthétiques seulement.
Branche active : cx-tty-concession-capture-helper-03dec dans le worktree PC ci-dessous.

Dernier pin profil injectable :3bdbd11ad615840fc83eaf35662581f2110fe83e,
5contrats CPU verts25,91s ; API DealerProfile en fin de ce rapport.
Les pins3cdb/5c255 plus bas sont les étapes précédentes ; aucun GO Vertex
ou verdict du juge réel n’est donné par cette qualification.

Dernier pin profil auxiliaire :5c25548a5aaf95f184678476bf5901e40a12db6a,
4contrats CPU verts24,25s. DealerSources a3clés dont small. Les pins8a4/a6
plus bas sont les étapes antérieures. Limites pipeline scout et juge métier
libre consignées en fin de ce rapport ; aucun GO réel ou film déduit.

Dernier pin helper/hook qualifié :8a4c8fc0ba6cf03e4c63573809e66b0ff0644a9a,
3contrats natifs verts21,05s ; API prepare_complete_with_host documentée
en fin de rapport. Les pins a6d44/4b98 plus bas sont les étapes précédentes.

Reprise capture actuelle :branche cx-tty-concession-capture-helper-03dec,
source qualifiée a6d44d5e0d6610d22d90c6a28c816ee223c5f600. API et validations
du helper en fin de ce rapport. Le pin521970 plus bas est sa base commune
initiale, pas la tête courante de travail.

**Ordre Lucie : PC uniquement.** Le worktree tablette est conservé sans
nouvelle mutation. Reprise active sur luciepc :
`/home/lucied/git_workspaces/tty/21-11-2026-tty-card`, branche personnelle
`cx-tty-concession-pc-reprise-03dec`, issue du rapport publié aecf0bcab4.
Code effectivement qualifié :9eaaf77557c16f0834073562e9de759c8a8e36e0.
Target unique PC :`/home/lucied/.cache/rag3weaver-build/target-cx-tty-wt/21-11-2026-tty-card-crate`.
Journaux PC :`/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-03-concession`.
Archives du complet et des contrôles finaux présentes sur PC, manifestes
477193856b7c68a502ab27250e08964745439c9e19676faf469714eb39cff91a et
6603bb6689cd801dc2afbe0510b19c590a4be8763f79782872d7ec3e92e6dcb5 vérifiés.
Worktrees propres au transfert ; aucune modification non publiable relevée
sur le périmètre actif. Aucun nouveau run, build, film ou archive pour ce
transfert, aucune copie de preuve vers tablette et aucune suppression.
Les chemins tablette plus bas sont historiques ; toute reprise se fait sur PC.


Mandat de Lucie : préparation ET témoin du §4 de la page05 orchestration du
2décembre, au-delà d'un échange, doubles uniquement, aucun Vertex. La page05
est lue dans l'arbre de Lucie (non suivie sur origin/master au début), en lecture
seule. Témoin magasin PR1232/da818e1fda acquis dans l'ascendance de la base.

Ticket avant diff :
`docs/tty/tickets/2026-12-03-prouver-la-concession-a-deux-agents-par-les-outils.md`.
WT `~/git_workspaces/tty/03-12-2026-concession`, branche actuelle
`cx-tty-concession-union-3`, composée sur9605f8ba3642693f0a2e21aee48ed511ca0cfac3.
Anciennes branches two-agents et routing-2 conservées. Pin de qualification
9eaaf77557 :construction20,34s et complet25,35s verts. Journaux
union-build-iterator.* et union-complete-first.* sur luciepc, source/rc séparés.
Gates/policy/scope/B1 sur ce même SHA à relever dans final-*.log.
Ancienne assertion registre persistant rouge séparée, non supprimée. Aucun fichier Banc,
runtime Archi ou A2 modifié. Chaque commit poussé sur sa branche.

PC : WT tty/21-11-2026-tty-card, cible target-cx-tty-wt/21-11-2026-tty-card-crate,
helper run-union.sh <SHA> <filtre> <label>, sous poste cpu32G. Pas de dépôt de
composition autorisé présumé. Ticket reste ouvert ; capture et passage au réel
avec Banc après premier complet qualifié, aucun Vertex ici.

## Pièces, pas solution ni oracle donnés aux agents

Le générateur historique ne contenait pas de prix sur demande. Variante
séparée `python3 -I generer.py --with-on-request` :
`concession-stock-vo-sur-demande.xlsx`, quinze lignes de données pour quatorze
annonces (un doublon), treize modèles ; une annonce VO-SUR-DEMANDE porte
littéralement « sur demande ». Son oracle `attendu-sur-demande.json` garde
les six réponses connues et ajoute le piège du prix inconnu.

Seuls XLSX et modeles.json sont copiés sous pieces/ dans le workspace des
agents. Ni attendu*, ni backend/ historique ne s'y trouvent. L'oracle est
réservé au juge. Le template donnees livré est créé par l'outil create_backend,
avec copies des pièces, et non préinstallé par le témoin.

Deux tests Python vérifient le prix inconnu et deux générations byte-identiques.
Le rouge d26bef2bc7 donne None au lieu de « sur demande », avant correction.
La variante générée est verte après correction du générateur. Un contrôle
séparé régénère le défaut historique : oracle/modèles mêmes octets, XLSX mêmes
feuilles et cellules. Le package openpyxl3.1.5 est installé dans un venv de
cache propre à cet essai ; son absence initiale est un refus de dépendance,
pas le rouge fonctionnel du prix inconnu.

## Chemin utile déclaré et réellement exécuté

Fichier propre :
`src/daemon_host/teammate_tests/concession_two_agents.rs`, fonction path(delegate).
Le script ne produit que les réponses modèle ; les réponses d'outil, registre
et fichiers sont ceux du produit. Les fabriques chat ET modèles nommés sont
des doubles locaux, sans repli sur un fournisseur. Le catalogue du rôle enfant
ne contient que dealer-test-only ; aucun secret, Vertex ou modèle réel appelé.

| Phase | Outil réel | Ce que le juge observe |
|---|---|---|
| découverte des pièces | list_files pieces/, depth all | noms XLSX et modèles trouvés |
| espace de travail déclaratif | create_backend template donnees, files | backend vide créé par l'agent, pièces copiées |
| inspection XLSX | describe_document | feuille Stock VO annoncée |
| lecture des cellules | document_range Stock VO,0,30 | VO-SUR-DEMANDE et texte sur demande réellement lus |
| demande à l'équipier | run_graph, AgentTurnNode dealer-inspector | tour, rapport, trace et registre réels, sans ticket simulé |
| lecture enfant | document_range, puis rapport | réponse brute conservée, observation positive exacte exigée |

Le premier témoin prouve l'inspection ; le second poursuit jusqu'au premier
pré-requis manquant. Les noms atelier-vo/dealer-inspector appartiennent à ce
préflight, pas à l'oracle du catalogue final. Le juge final devra suivre le
chemin utile déclaré par l'agent vers son livrable (manifeste et interface de
filtre/fiche), sans imposer noms d'entités, outils ou découpage.

Les premiers refus de délégation étaient des erreurs de fixture, conservées
séparément : paramètre text au lieu de string, échappement JSON, paramètre json
au lieu de list, puis hôte sans se_connaitre. Ils ne prouvent aucun défaut de
capacité. Sur33c81, une assertion trop large acceptait aussi la phrase négative
« La lecture ne prouve pas le prix sur demande » ; ce témoin n'établit donc pas
la lecture enfant. Source1750bc24a0 exige désormais le rapport positif exact et
conserve child_results bruts. Ne pas transférer la conclusion33c81 à cette source.

## Frontière observée et coordination

Source figée **1750bc24a0ce4e49e66f6deb98d0cd4fdde3ecf6** :
**1PASS/1FAIL/0ignored**,7,32s ; validation-nay3b4iu ROUGE, rcappelant1.
Inspection parent verte (quatre vrais appels) ; délégation tentée (cinquième
appel), enfant deux appels modèle. Premier blocage observé, réponse brute
child_results : `{"error":"unexposed tool document_range"}`.
Le tour est pourtant marqué finished et sa trace outcome ok. L'assertion du
rapport positif exact refuse cette réussite apparente. Ce n'est pas le rouge
de persistance affirmé sur33c81 : la lecture enfant manque plus tôt.

Lecture source, mécanisme candidat à confirmer par le propriétaire :
teammate.rs branche les adaptateurs sur t.id ; agent_adapters.rs choisit les
outils du backend de cet adaptateur ; l'appel parent à un backend créé ne
prouve pas que le contexte du sous-tour soit transporté. Le mauvais marquage
ok de la trace ne suffit pas à conclure la cause exacte. Aucun changement
runtime/A2 entrepris pour contourner ce refus.

Preuves PC + copie locale,58fichiers661172octets,zéro écart taille/SHA :
`~/.cache/rag3weaver-build/archives/tty-concession-preflight-20261203-1750bc24a0/`.
Manifeste SHA256 :
`46a7d2200c68a0dee99d46986f5fb564d8665cd466c18057efd80a51bee7c148`.
Journaux complets, charge,source,rc,validation finale et refus antérieurs
séparés, tests Python et comparaison historique conservés. Bâti à luciepc,
poste CPU32G/jobs8/timeout30m-KILL30s, target tty existant. Lib épinglée
rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF.
Aucun provider réel : les deux fabriques sont des doubles locaux. Archi est propriétaire du runtime de délégation :
sa réponse distingue un tour synchrone AgentTurnNode et une vraie tâche Ruche
persistante. Son lot de streaming live ne promet pas delegate/reply/wait ni
cycle de ticket. Le préflight doit arrêter au premier manque réellement observé.

Banc réserve navigateur.rs,browser_film.rs,capture_gate.rs,two_agent_ide_tests.rs,
team_model_factories.rs,campaign_registry*.rs et ses docs/prévol. Capture HD :
set_capture_viewport1920x1080 avant start_filming, stabilisation première image,
verify_hd_file avant agents/export. Aucune capture concession ni L1 lancée ici.

## Non réalisé et critères de la suite

- Deux acteurs persistants dans la Ruche, adressage d'une reprise après refus.
- Découverte devenant un ticket réel, création puis attribution depuis les outils.
- Backend métier construit depuis les pièces par le second agent, sans solution fournie.
- Juge sur livrable libre : filtre prix numérique excluant inconnu, puis ouverture
  fiche ; confrontation à l'oracle côté juge, pas à la réponse verbale du modèle.
- Échec de vérification réel, retour au même équipier, réparation puis nouvelle
  preuve ; clôture du ticket seulement après succès observé.
- Capture IDE du parcours exécutable coordonnée avec Banc après levée des blocages.

Aucun témoin rouge n'est déposé comme lot qualifié ; pas de check_features ou
passe globale prétendue verte. Les capacités manquantes restent au ticket,
avec porteur attendu et preuve, avant transmission et avant nouvelle reprise.

## Retours des propriétaires

ED ne connaît pas de ticket pour document_range inaccessible à l'enfant : le
ticket concession reste porteur, sans doublon ED créé. L'ancien A2 call_with
ne prouve pas cette entrée ; son vert n'est pas transféré. Le rapport Archi
271483e475 sur analyste/lecture traite bus/parent/projection scoped et ne
qualifie pas l'accès documentaire enfant. Aucun verrou ED sur agent/adapters.

Banc accuse réception du rouge1750 et réserve ses fichiers ; il attend
l'incrément résolu et les doubles complets avant la capture de cette même
concession et de son oracle. Aucun GO réel ou verdict concession vert n'en
est déduit. La tentative magasin/équipe Banc reste indépendante ; aucun de
ses plafonds, providers, scripts ou fichiers n'est modifié ici.

Contrôle documentaire sur l'arbre commité : check_tickets VERT955 en-têtes,
391 ouverts/564 fermés ; WT propre après push. Archi sollicité sur le premier
blocage ; sa prise corrective et sa source compatible restent à recevoir.


## Audit strict demandé par Lucie : effets réels, refus non clos

Seule la génération modèle est doublée. Le harnais initialise le dépôt/hôte
jetable, dépose le but et les deux pièces, puis observe. Il ne crée aucun
ticket client, affectation, catalogue ou clôture à la place des agents.
L'arrêt de l'hôte après les observations est le teardown du témoin : il
n'est pas utilisé comme preuve de résolution ou de clôture du travail.

Un défaut du script de préflight est corrigé : step_done était dit réussi
même après le refus enfant. Rouge prépublié **e12e4c8758**,0PASS/1FAIL/0ignored,
2,21s : « an observed refusal must not be declared successful » ; les vrais
appels et les fichiers copiés étaient déjà conservés. Le script appelle
maintenant les vrais edit_plan et step_done(succeeded=false), avec question
ouverte et item blocked ; aucun retour d'outil ou état n'est fabriqué.

Sur **acceb54679de22c768963bea4cca456f3e33599a**, passé après push :
**2PASS/1FAIL/0ignored**,6,02s, validation-18q4ctc4, rc1.
Inspection parent et audit de maintien ouvert sont verts. Le témoin de lecture
enfant reste rouge pour document_range non exposé. Cela ne qualifie pas un
parcours concession complet ni la future persistance enfant.

Le vrai but catalogue/filtre/fiche/tickets est donné au parcours principal.
Après le blocage, la trace de l'hôte comporte sept appels parent : list_files,
create_backend,describe_document,document_range,run_graph,edit_plan,step_done.
La boîte montre succeeded=false et une question ouverte ; le plan relu est
blocked. L'autre test vert termine seulement son propre but limité d'inspection,
pas le catalogue client. La trace vient de host.chat_state ; les effets sont
relus : manifeste réellement créé, tailles des pièces copiées et égalité avec
les entrées, contenu du manifeste, contenu du plan. Pas une trace reconstituée
à partir du chemin scripté. Les réponses enfant brutes sont conservées aussi.

Archive PC et copie locale vérifiée sans écart taille/SHA :
`~/.cache/rag3weaver-build/archives/tty-concession-strict-audit-20261203-acceb54679/`,
43fichiers1356122octets hors manifeste ; SHA256
`f524ad74beeed221bb1153704cd233fd3a531810762082fe50f5a2ce2b5ff2a9`.
Rawlogs des rouges/verts,preuves Common,source,rc,charge et trois objets observés
extraits des logs, avec boîte/transcript/effets réels. Les archives1750 et33c81
restent distinctes et préservées.

Archi confirme en lecture source les deux mécanismes à traiter : fabrique
capturant le backend de tâche puis non recadrée par l'aiguillage vers donnees ;
classement Offered.call qui ne reconnaît pas {error:...}. Pas de correctif
concurrent entrepris, pas de vert runtime transféré depuis le raccord live.

**Passage à Banc** : dès le premier parcours COMPLET qualifié, transmettre
ensemble scénario/script figé, trace réelle, livrable/chemin utile et le MÊME
oracle de cette passe. Oracle courant juge-only :
`tests/fixtures/demo-concession/attendu-sur-demande.json`, SHA256
`27b7e53d506dbd8ed9e3df2b96206efaaaac209ce5617e3521ca12e241b9fc8c`.
Banc a reçu cette frontière ; ce préflight rouge n'autorise aucun réel
concession. Ticket/affectation,travail métier,filtre+fiche,correction et clôture
restent à exécuter par les outils des agents et à observer jusqu'à résolution.
Aucun Vertex, L1 ou changement A2 dans ce travail.

## Porteur actuel de la capacité manquante

Lucie confie à ED la politique d'outils généralistes AgentTurnNode
(omission=accessibles,vide=aucun,rôle borne,explicite intersection). Archi a
libéré AgentAdapters/Node et transmis les constats de backend capturé et de
classement {error}. Son live1dbbf644b13777652015a98ed331171a2dc20809 est
qualifié mais ne contient aucun correctif de contexte/outils pour concession.
Aucun de ses verts n'est transféré ici.

ED reçoit le pinacceb complet, baseb598e3a3e23f0bf6fa3b2abfd8c1d4396af03fa7,
chemin du témoin et condition exacte : liste EXPLICITE document_range, graphe
joué sur le backend créé donnees. Cette condition de contexte reste distincte
et à vérifier après le correctif omission/vide ; pas de second routage enfant
créé par TTY ou Archi. Le ticket ED dédié annoncé sera relié à réception.
Reprise du parcours après capacité corrigée compatible, sans rejouer le même
refus à l'identique ni modifier A2 gelé.


## Précision directe suivante : deux verrous après routage

Lucie distingue explicitement le généraliste ED et le refus document_range
EXPLICITE du parcours concession : ce dernier reste ici, à qualifier avec
Archi. Pas de doublon agent_adapters ni de second routage local. Le portage
ED annoncé plus haut ne doit donc pas être lu comme résolution ou transfert
de ce défaut explicite.

Avant attribution et vérification métier, exiger après correctif : cellule
Prix réellement lue par l'enfant depuis le backend créé, sur la ligne de
VO-SUR-DEMANDE ; puis refus d'un backend existant hors portée, créé par les
vrais outils d'une autre tâche. Le juge observe la réponse et la portée ;
il ne crée pas le livrable ni l'affectation. Noms inexistants et échecs de
syntaxe/exposition ne satisfont pas ce second témoin. Les deux tests devront
être verts sur source compatible figée avant reprise des étapes suivantes.
Aucun nouveau rejeu du refus inchangé n'a été lancé pour cette précision.


## Deux verrous concession verts après composition routage

Branche neuve cx-tty-concession-routing-2, candidat Archi46ffa64e04 + fixture436746
intacte, source **8f906440a8f6af099a8a4b9e65113e63e43d983d** :
**2PASS/0FAIL/0ignored**,13,19s, validation-xghpmzt_ VERT.
Filtre joué uniquement concession_two_agents::routing_gates : pas qualification
transférée aux anciennes assertions de persistance ni au parcours complet.

Premier retour XLSX enfant : ligne dont le même objet values contient
VO-SUR-DEMANDE et colonne Prix/column9 « sur demande », path du vrai classeur.
Deuxième : backend hors-portee réellement créé par un autre modèle/agent via
create_backend dans un dépôt de contrôle distinct, existant avant tentative ;
refus réel « not one this task created », ok=false, status.tools.state=error,
aucune donnée des deux sentinelles privées retournée. Chaque enfant a deux
appels modèle, seul celui-ci est doublé.

Le premier essai1807 était0/2/0 avant les conditions de preuve : B2 modifié
non commité dans le dépôt de déclarations donc perdu à la copie de tâche ;
puis pièce privée reversée par la tâche de contrôle au dépôt partagé. Ces
refus de fixture sont archivés et corrigés : bootstrap B2 racine commité avant
ouverture des tâches, assertion de sa conservation effective ; dépôt étranger
séparé pour le contrôle réel. Aucun scope forgé depuis TLS/ports/session,
aucune mutation du runtime pour obtenir ce vert.

Archive PC et copie locale23fichiers632178octets,zéro écart taille/SHA :
archives/tty-concession-routing-gates-20261203-8f906440a8,
manifeste f1df09a79c85d38e096463bd9018b8219cbb82c67edc027670e5ef6dc6d99763.
Rawlogs des deux passes,sources,rc,Common et objets observés conservés. Le
modèle principal garde son vrai plan ouvert : le catalogue n'est pas résolu.

Ces deux verrous lèvent la borne documentaire pour préparer la suite réelle
attribution/travail/vérification. Pas de dépôt de composition ni de parent
pousseur accepté présumé ; F9/régressions du candidat Archi restent distincts.
Aucun enfant Ruche persistant, ticket client ou catalogue complet qualifié ici.


## Ticket créé et affecté par les outils, puis premier blocage de construction

Après les deux verrous verts, source142a355176 : **1PASS/0FAIL/0ignored**,
20,47s,validation-ecwtpv42 VERT. Le modèle orchestrateur crée le Markdown
par edit_file, lit, affecte Pour=dealer-inspector par un deuxième edit_file,
puis relit. Le juge retrouve le ticket par titre/contenu et champ Pour dans
la table canonique, et sa carte dans host.board. Aucun fichier promu ou écrit
par le juge ; ticket ouvert, vrai plan restant bloqué, pas de catalogue livré.
Le nom choisi par le modèle n'est pas imposé au juge.

Archive PC/local vérifiée :10fichiers269722octets,
archives/tty-concession-ticket-20261203-142a355176 ; manifeste
5d60c8dd2e9503c3e2d838cb7b329b96e3397641f53846283b9a2339ef02357b.
Trace de l'hôte,board réel,table tickets et effets conservés.

Incrément suivant sur **79bff007349492732789283e7bc250d1b7ee2979** :
**0PASS/1FAIL/0ignored**,20,03s,validation-vcd9fd2h ROUGE. Après ce même
vrai ticket, l'équipier est rappelé pour lire la déclaration du backend créé
avant de publier catalogue et fiche. Appel réel read_declaration(path=backend.json)
explicitement demandé ; retour brut `{"error":"unexposed tool read_declaration"}`.
Quatre appels modèle enfant au total (inspection puis tentative de lecture).
Statut outils correctement en erreur, même si boucle finished. Travail reste
ouvert ; le juge ne transmet pas son propre readback du manifeste au modèle.

Archive PC/local10fichiers265573octets,taille/SHA sans écart :
archives/tty-concession-builder-read-20261203-79bff00734 ; manifeste
18212223da56d2d1a05b1809dba284cae6dd088c31264f38573dec4c73d276f2.
C'est un nouveau refus d'opération, pas un reclassement du routage document_range.

Lecture source du lot généraliste EDd7bde1f62c03c84eb5c90afaca0e86158ce3cdac :
DeclarationTools est placé dans son enveloppe OutilsDuChat. Cette dépendance
n'est pas encore composée dans notre46+fixture. Avant d'annoncer un nouveau
correctif, coordonner avec ED/Archi un pin compatible des DEUX mécanismes et
rejouer ce témoin sur source figée ; aucune copie d'adaptateur ou second routage.
Laisser la base réelle inchangée plutôt qu'écraser backend.json à partir d'une
structure supposée. Catalogue,filtre+fiche,retourcorrectif et clôture encore à
faire par les outils. Aucun Vertex et aucun dépôt de cette source rouge.


## Union qualifiée ciblée, puis construction réelle

Source exacte fe243e9c97 sur union9605 : lecture read_declaration **1/0/0**
19,96s ; gates XLSX/hors portée **2/0/0**13,33s ; ticket réel **1/0/0**
21,10s ; audit **1/0/0**10,19s ; politique ED **12/0/0**12,90s ; portée
**4/0/0**5,03s. Aucun ignoré. Le refus read_declaration précédent est
levé sur cette composition, sans modification TTY du runtime.
Archive PC/local archives/tty-concession-union-fe243-20261203 :18 fichiers
logs/source/rc, manifeste6a1ee4a23538e08430b616c51c2313fe7e539b0f4376f274ee8835ab6b7a4a49.
Pas de F9 ni de parcours complet déduits.

Incrément a10cf97090 poussé : réponses modèle pour construction par les
vrais outils read_declaration/run_graph/declare. Les données doivent venir
des lectures réelles XLSX et modèles ; aucune entité ou résultat outil
préfabriqué par le juge. Test discriminant de construction en qualification.
Le catalogue initial ignore volontairement le filtre : un parcours complet
devra observer ce défaut par requête réelle, retourner à l’équipier, puis
vérifier le correctif avant clôture. Ce stade reste ouvert ; aucun GO réel,
aucun Vertex ni dépôt de composition.


### Premier refus de construction, a10cf97090

0/1/0 en7,15s, validation-klhc05l_ : read_declaration réussit, puis
ReadDocumentNode(path=files/modeles.json) retourne No such file or directory.
Diagnostic source backend.rs/a_document_is_read_by_bounded_views_never_whole
et document_nodes.rs : le chemin est déjà relatif à la racine files du backend.
Le script modèle doublait ce préfixe. Correction des deux chemins documentaires
dans les réponses modèle uniquement ; aucun correctif runtime ni vert produit
présumé. Log brut, source,rc,full et validation conservés séparément.


### Lecture JSON et indices de lignes

Source2c9a5da5d9 :0/1/0,15,01s, validation-qmwp8ix0. Le chemin corrigé
atteint modeles.json ; ReadDocumentNode refuse explicitement les formats
autres que tableurs. Réponse réelle conservée. Le modèle choisit désormais
read_declaration(files/modeles.json), déjà accessible dans son périmètre,
et dérive ses entrées uniquement du contenu retourné par cet outil.
Correction associée des indices header_row :2/0, comme document_nodes.rs
les définit (depuis zéro). Assertion renforcée :14 annonces effectivement
ingérées. Aucun résultat de lecture ou ingestion fourni par le juge.


### Déclaration de l’entité, source30c12c3bbd

0/1/0,19,66s, validation-kmcvv5xq. Les deux lectures sont maintenant
réelles et réussies. DeclareEntityNode refuse sa définition : signaux hybrides
par défaut sans champ de contenu. Le modèle choisit explicitement BM25 pour
ce catalogue structuré, sans demander d’embarquement ou de service externe.
Le refus de validation est correct ; ce n’est pas un défaut d’accessibilité.
Aucun contournement de validation ni résultat DDL simulé.


### Forme sérialisée des signaux

Source d1fca5964c :0/1/0,18,38s, validation-fl5qb9my. Refus réel de DDL :
la configuration attend une séquence de signaux, pas la chaîne BM25.
Référence relue config.rs et SearchSignals::Deserialize : signals=["bm25"].
Correction de la réponse modèle ; aucune modification du validateur.
Le témoin complet retour-correction/clôture est préparé, mais ne sera joué
qu’après construction verte. Ses résultats ne sont pas présumés.


### Contenu requis par le moteur

Sourcea638b597c4 :0/1/0,19,19s. La configuration BM25 passe la validation
Rust mais le moteur refuse encore l’entité sans champ de contenu. Trace
exacte conservée : Entity Vehicule has no content fields. Le modèle déclare
version comme isContent=true, tout en gardant uniquement bm25 ; pas de
service d’embarquement ajouté. Cette étape distingue validation configuration
et ouverture réelle du schéma, sans attribuer un succès à la seule validation.
Archive des quatre premiers refus vérifiée PC/local :36 fichiers845545octets,
manifest37078d2d50a838f763a3c898ecd6c6f8774638c5ca1bd89a27ebab7192d07448.


### Transformation réelle, source37998596c4

0/1/0,18,74s, validation-4jz0c_xk. Entity créée réellement ; ingestion
arrêtée sur Function not found: to_lower (()). Le script modèle traitait
trim(), qui modifie en place et retourne (), comme une expression chaîne.
Correction de trim et replace dans les réponses modèle uniquement. Le refus
Rhai est conservé ; pas d’ingestion prétendue ni de succès inventé.


### Ingestion acquise, publication refusée avant exécution

Source5c62d73ebd :0/1/0,20,38s, validation-9irkstow. Huit réponses outils
réelles : les lectures, la création d’entité et l’ingestion passent ; le
rechargement de backend.json refuse le catalogue initial car son paramètre
filter déclaré n’est pas utilisé. Rien n’est écrit par ce declare refusé.
Le scénario de retour correctif doit porter un graphe valide mais incorrect
fonctionnellement : premier modèle applique l’énergie demandée et omet le
prix, correction ensuite requise par une vraie réponse de requête. Pas de
résultat de vérification simulé pour éviter la garde des paramètres inutilisés.


### Publication70b9eb4ae3 et défaut de ports distinct

0/1/0,20,97s,validation-haxmeebx : ingestion réelle14 annonces, mais
publication refuse Results→Map entre sélection et Rhai. Ticket distinct
2026-12-03-rhai-annonce-la-lecture-des-resultats-mais-refuse-leur-port.md ;
aucun runtime TTY modifié. Ce raccord n’est pas requis pour le catalogue.
Le contre-exemple valide choisi pour la suite est un filtre correctement
paramétré, mais limité à1 annonce ; l’équipier devra enlever cette troncature
après retour du superviseur. Le juge comparera ensuite l’ensemble des réponses
au même oracle indépendant. Aucun résultat outil fabriqué pour ce cas négatif.


### Refus de compilation du harnais, source561e524711

validation-ps66bits : E0631 dans la fermeture de vérification, argument
&&Value au lieu de &Value attendu par Iterator::all. Aucun test exécuté et
aucun résultat produit déduit. Correction du type de la fermeture du modèle
doublé, pas du runtime. Huit rouges précédents archivés :73 fichiers,
manifest b6eb0a8893bafc0911520d5b23a186d053519d49bb2fb87b2877435f88086a55 ;
manifest-first-36.json conserve aussi le premier manifeste37078 intact.


## Premier parcours outillé complet qualifié — 9eaaf77557

**1PASS/0FAIL/0ignored en25,35s**, validation-_rmyycwt. Sur le même pin,
construction seule **1/0/0 en20,34s**, validation-779kzkn4. Les deux fabriques
modèle sont doublées ; tous appels et effets métier sont réels.

1. Lecture XLSX et découverte de la cellule sur demande ; création du backend
   par create_backend avec les deux seules pièces.
2. Vrai ticket écrit, relu, affecté à dealer-inspector et visible dans la Ruche.
3. L’équipier lit les déclarations et le JSON réel des modèles, crée Vehicule,
   ingère14annonces et publie catalogue_vo/fiche_vo par les outils.
4. Le superviseur appelle le filtre livré :1réponse, troncature réelle par limit=1.
5. Retour au même acteur déclaré dealer-inspector, qui lit le graphe réel et
   déclare son correctif limit=0. Nouveau filtre :6réponses ; prix exacts et
   ensemble identiques à l’oracle indépendant. Fiche d’une réponse ouverte,
   puis VO-SUR-DEMANDE :prix_ttc null, prix_statut sur demande, jamais zéro.
6. Après ces preuves seulement :edit_file du ticket depuis sa lecture réelle,
   mkdir puis mv par run_command, read_file du chemin closed ; en-tête résolu,
   Pour préservé, preuves ajoutées, ticket absent de la table ouverte. Vrai
   step_done(succeeded=true) ensuite. Le juge n’effectue aucune de ces actions.

Chemin utile déclaré par la réponse de l’équipier : backend créé atelier-vo,
filter={graph:catalogue_vo,param:filter}, card={graph:fiche_vo,param:filter},
columns déclarées. Le juge suit ce protocole et ne fixe pas noms d’entité,
graphes ou colonnes. Les références attendues de l’oracle sont VO-00018,
VO-00025,VO-00051,VO-00053,VO-00072,VO-00081.

Archive PC et locale vérifiée :
archives/tty-concession-first-complete-9eaaf77557-20261203,
20fichiers965465octets, manifeste
477193856b7c68a502ab27250e08964745439c9e19676faf469714eb39cff91a.
observed.json est extrait de la ligne brute conservée, pas reconstitué ;
log/source/rc/full et validations restent distincts. Oracle joint inchangé
attendu-sur-demande.json SHA27b7e53d506dbd8ed9e3df2b96206efaaaac209ce5617e3521ca12e241b9fc8c.
Banc prévenu immédiatement avec scénario, trace et même oracle pour préparer
prise IDE puis réel selon son prévol. Aucun Vertex lancé par TTY.

### Frontières encore ouvertes

Le complet utilise trois tours AgentTurnNode du même acteur déclaré : inspection,
construction, correction. Il ne prouve PAS un enfant tâche Ruche persistant,
ni delegate/reply/wait. L’ancien témoin historique
 a_concession_delegation_keeps_a_child_for_the_supervisors_failed_verification
est rejoué séparément sur9ea : **0/1/0 en10,41s**, validation-359ni3e1 ;
lecture/report verts, dealer-inspector absent du registre host.agents.
Ce rouge est conservé sans suppression ni affaiblissement de son assertion,
transmis à Archi et distinct du parcours outillé complet. Pas de lot global
vert, de F9 ou de dépôt présumé. Les pins live/routage/union restent distincts.

Capture IDE pas encore jouée ici. Banc confirme les APIpub(crate) réutilisables
Navigateur/Film, viewport1920x1080 avantstart_filming, premièreimage stabilisée,
prepare_model_capture avantmodèles, contrôle ffprobe et images décodées ; ses
helpers de scénario sont privés, à porter dans un module propre ou par Banc.
Le livrable testé existe sur l’hôte jetable pendant le run ; ce témoin n’est
pas un export de base à rouvrir ensuite. La prise IDE doit recréer le même
scénario, sans remplacer le travail des agents par un backend préconstruit.


## Contrôles finaux et passation Banc

Tous joués sur9eaaf77557, sans transfert des verts des parents :

| Contrôle | Verdict | Durée | Validation |
|---|---|---|---|
| XLSX même cellule et backend étranger existant |2/0/0|13,78s|l8smylmt|
| Création/affectation ticket et Ruche réels |1/0/0|18,70s|7or9xemw|
| Audit maintien ouvert et effets réels |1/0/0|4,23s|fhbqqrjv|
| Politique outils délégués |12/0/0|12,57s|ar4_3j_d|
| Contexte et portée backend créé |4/0/0|4,98s|ld4alzao|
| AgentTurn/rôles, module complet |8/0/0|3,33s|q211pecj|
| Ancien contrat enfant Ruche persistant, séparé |0/1/0|10,41s|359ni3e1|

Les deux seuls tests du sous-module rôle sont aussi verts1,18s avant le
module complet ; ils ne s’ajoutent pas aux8tests uniques. Construction et
complet restent les deux validations distinctes décrites plus haut. Aucun ignoré.
Pas de verdict global vert : le rouge de persistance est gardé, expliqué et
non attribué au routage ni aux outils. Archi confirme la frontière, aucun
correctif persistance actif dans son mandat courant ; ce ticket garde la reprise.

Archive PC/local des contrôles finaux, taille/SHA vérifiés sans écart :
archives/tty-concession-final-checks-9eaaf77557-20261203,
65fichiers1313929octets, manifeste
6603bb6689cd801dc2afbe0510b19c590a4be8763f79782872d7ec3e92e6dcb5.
Chaque source/rc/raw/full/validation est conservé sous son label ; le rouge
historique est distinct des contrôles verts. Liste des fichiers modifiés
contre9605 jointe : aucune modification des runtime/adaptateurs ni fichiers
réservés Banc. Source et oracle figés, aucun enqueue/redépôt/L1/A2/Vertex.
F9 non joué pour ce paquet de scénario, aucun dépôt de composition proposé.

Banc accuse réception du premier complet, prend la préparation priseIDE/film
après sa qualificationboard active. Il conserve même scénario, source9ea,
trace observed.json et oracle27b7, sans éditer les fixtures TTY en parallèle.
Pas de Vertex concession avant parcours/cadrage/prévol qualifiés. Le présent
rapport et le ticket distinguent ce qui est réalisé de la capture et des
capacités persistantes encore à faire. La garde des tickets du dépôt est verte.


## Contrat du helper de capture partagé avec Banc

Base commune acceptée :521970dd8a0c34f30dfefb0c9a2600fa8aa53938,
source historique qualifiée9ea et oracle27b7 intacts. Branche personnelle PC
cx-tty-concession-capture-helper-03dec ; même worktree et target tty. Banc
accepte le montage d’une vraie tâche inactive, puis son initiation uniquement
par Composer Tiptap/Envoyer de l’UI, capture et identités prêtes avant génération.

Extraction test-only dans le module TTY :prepare_complete(wrap_chat,wrap_named)
retourne un propriétaire du sandbox, hôte vivant, manifeste/parent/tâche,
question et observations partagées. Les wrappers reçoivent les ModelSource
résolues avant construction des fabriques gardées. Le montage ne publie pas
la question, ne lance pas run_teammate et ne crée aucun ticket/backend/livrable.
Snapshot observe sans shutdown ; judge_complete réutilise le même oracle et
les assertions9ea ; finish sépare la fermeture de l’observation et du jugement.
Le wrapper natif reste responsable de son ancien lancement/attente/join.

Les identités de source du montage seront explicites et inertes : racine
concession-orchestrator-double, enfant dealer-test-only dont model correspond
au CallbackLlm concession-inspector-double ; large vide garde la fabrique
ChatModel racine. Leur résolution réelle précède les wrappers. Aucun accès
fournisseur, nouveau runtime, adaptateur ou backend préconstruit. Source du
helper à qualifier de nouveau ; aucun vert du pin9ea transféré au refactor.
Rouge persistance359ni3e1 conservé séparément, pas affaibli. Banc ne modifie
pas les fixtures TTY et reprend son raccord Film après réception du nouveau pin.
Tout travail, preuve et qualification restent exclusivement sur luciepc.


### Préparation inactive, rouge puis correction

Pinbd81e85e4d, capture-helper-before :0/1/0 en7,08s,
validation-r6brlraz. Le contrat observe8tentatives de fabrique avant retour,
refusées par capture_not_ready ; aucune réussite métier ou génération admise.
Le nouveau wrapper prepare_complete conservait le démarrage du point d’entrée
historique. Correction :seul le wrapper natif lance, attend et joint ;
prepare_complete retourne sans question ni worker.

Snapshot n’utilise plus chat_state, qui crée un client modèle pour lire sa
jauge. Il observe le journal JSON réellement persisté par l’hôte ; avant toute
génération, son absence est explicitement dite not_started. Une absence après
génération reste un refus, jamais un faux transcript vide. Le contrat exige
zéro tentative de fabrique aussi après snapshot, et hôte toujours vivant.
Code et bruts restent exclusivement sur PC ; validation native neuve à jouer.


### Contrat inactif qualifié sur a1082279e2

capture-helper-inactive :1/0/0 en0,93s,validation-erdwaoif. Avant retour et
après snapshot :zéro fabrique tentée, zéro génération, aucune question publiée,
aucun backend métier créé, hôte vivant. Le rouge7,08s du démarrage prématuré
reste conservé sous son propre label. Contrat natif de relance et identités
exactes ajouté avant qualification :il ne représente ni un film HD ni une
CaptureGate prête ; Banc garde ces vérifications réelles. Aucun vert9ea transféré.


## Helper partagé prêt pour la prise IDE scriptée — a6d44d5e0d

Source poussée et jouée :a6d44d5e0d6610d22d90c6a28c816ee223c5f600,
branche cx-tty-concession-capture-helper-03dec. Huit témoins joués, zéro échec,
zéro ignoré dans cette sélection ; aucun verdict global ou F9 déduit :

| Contrôle exact | Résultat | Durée | Validation |
|---|---|---|---|
| Préparation inactive + lancement natif aux identités exactes |2/0/0|8,21s|apa0z63b|
| Ancien point d’entrée complet |1/0/0|18,74s|8mc3lkqd|
| Deux verrous XLSX/portée étrangère |2/0/0|11,15s|7jciuyiv|
| Audit et effets du maintien ouvert |1/0/0|10,53s|d5b45w9f|
| Ticket réel créé/attribué/visible |1/0/0|18,71s|efo7i92n|
| Construction réelle du backend et14annonces |1/0/0|19,67s|d3z9o2uy|

Les deux contrats observent successivement zéro fabrique/génération avant
retour et snapshot ; puis, après préparation native explicitement terminée,
20générations racine/14équipier,19retours d’outils réels,filtre1→6, fiches,
clôture et step_done vrai. Les sources ModelSource et noms des clients sont
contrôlés exactement sur les deux rôles, sans ajout de Metered ni Scope.reserve.
Le signal de disponibilité de ce témoin natif NE représente PAS une image
filmée ni une CaptureGate qualifiée. Les contrôles HD et film restent chez Banc.
Oracle27b7e53d506dbd8ed9e3df2b96206efaaaac209ce5617e3521ca12e241b9fc8c inchangé.

### API test-only pour Banc

Import depuis un module enfant de daemon_host :
`super::teammate_tests::concession_two_agents` (module pub(super)).

- prepare_complete(wrap_chat,wrap_named) :chaque wrapper reçoit sa fabrique
  et &DealerSources, une BTreeMap<String,ModelSource> résolue réellement.
  Clés orchestrator et dealer-inspector, puis small depuis5c25548a5a. Cloner les sources pour les gardes ;
  armer le film avant toute génération. Le helper ne demande ni accord fictif,
  ni résultat d’outil ou ticket fourni par le juge.
- DealerFixture garde le sandbox et expose host:Arc<DaemonHost>,manifest,
  parent_id,task_id,task_manifest,task_name,question,sources. La tâche est réelle
  et inactive, les deux pièces seulement sont déjà dans son workspace.
- generation_counts() observe les appels generate, sans démarrer de modèle.
- snapshot() observe hôte/table tickets/mailbox/effets et journal de chat
  réellement persisté ; zéro fabrique. Pour juger la fin, attendre la fin du
  travail réel ; un journal manquant après génération n’est pas assimilé à un
  transcript vide réussi. Aucun shutdown dans snapshot.
- judge_complete(&Evidence) est l’unique jugement partagé du complet9ea :
  même oracle côté juge, protocole de livrable annoncé par l’agent, prix exacts,
  inconnus non assimilés à zéro, correction et clôture réelle exigées.
- finish(&mut self)->Result<(),String> :fermer les propriétaires HTTP/film
  côté Banc puis l’hôte ; le wrapper natif joint son propre worker. Drop garde
  un filet de fermeture. Aucun hôte personnel ni worktree supprimé.

### Point d’entrée UI à ne pas confondre

RO source TaskThread.tsx180-184,257-260 :son Composer Tiptap et bouton data-thread-send
sur /ide/code/{parent_id}/taches/{task_name} envoient la demande réelle à
/ide/teammate/mailbox et lancent la boucle équipier avec B2/StepTools.
Banc doit agir dans cette UI, jamais faire ce POST depuis le juge.
Le chat ordinaire /ide/code/{task_id}/chat passe par /ide/chat et
chat_turn_by(step=None) ; il n’est pas qualifié équivalent au lancement natif.
Banc averti avant sa prise, aucune capacité UI présumée depuis le natif.

Les capacités héritées de9ea restent resume_session=false,
streams_events=false,delegates_writes=false. Le helper ne crée pas d’enfant
Ruche persistant, ne prétend pas livrer son activité live et ne modifie pas
l’ancien témoin rouge359ni3e1. Aucune édition Nav/fixturesBanc/runtime.
F9,dépôt,film et Vertex non joués pour ce paquet.

### Reprise et copies

PC exclusivement :worktree /home/lucied/git_workspaces/tty/21-11-2026-tty-card,
target tty inchangé. Bruts propres à ce travail, uniques sur PC et non copiés
vers tablette : /home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-03-concession/
capture-helper-{before,inactive,contracts,legacy,gates,audit,ticket,builder}.*.
Source/HEAD distant/rc/log/full sont distincts ; validations citées dans
chaque log et conservées sur PC. Aucune nouvelle archive groupée ni nouveau film.

SHA des journaux bruts :before=90ec986b27ff5e88851644cd0630f9623e8289b30f124405f75c6872177f0312 ;
inactive=dfd5f95112ce27ddb6e026d13ff2d66117b60af07824c726bda1b614f2825138 ;
contracts=8afe60bacb0eb1e350084139128aa914a73124e78b40074df6afb2ed4e76ac03.
Le rouge avant correction (8tentativesfabrique refusées) reste distinct des
verts. Les anciennes archives9ea sont intactes. Code/docs poussés sur branche
personnelle ; aucun changement non publiable relevé dans ce périmètre.


## Hook de configuration d’hôte demandé par Banc

Base partagée4b98, ticketBanc405d7cf29c. Banc doit pouvoir installer son
Ledger synthétique explicite unique, token et racine de runs avant Arc et
se_connaitre. Ajout test-only prepare_complete_with_host(wrap_chat,wrap_named,
configure_host), configure_host:FnOnce(DaemonHost)->DaemonHost ; l’ancienne API
restera un délégué identité. Le hook ne lance aucun appel. Aucun changement
runtime/Nav/fixturesBanc ni duplication de Scope.reserve ou Metered.
Contrat natif prépublié :configuration une seule fois avant soi, même Arc<Ledger>
que le caller, token/runs préservés, préparation et snapshot sans génération.
Un premier refus du contrat doit être conservé avant raccordement du hook.


### Hook ignoré : rouge fonctionnel puis raccord

Source1197694653 :0/1/0 en1,84s,validation-h_kbf679. Configuration attendue
une fois mais observée zéro fois ; refus du contrat, pas échec de compilation.
Le hook est désormais transmis jusqu’au DaemonHost possédé, après les fabriques
wrappées et valeurs par défaut, avant Arc et se_connaitre. L’ancienne API
passe l’identité. Le host rendu déjà enregistré est refusé explicitement.
Aucun Metered/Scope ajouté ; le caller peut conserver le même Arc<Ledger>
que celui installé par son hook. Bruts préservés sur PC, qualification neuve
à obtenir ; aucun modèle, film, backend métier ou Vertex lancé par ce contrat.


## Hook d’hôte qualifié pour Banc — 8a4c8fc0ba

Source exacte8a4c8fc0ba6cf03e4c63573809e66b0ff0644a9a,
3/0/0 en21,05s,validation-dmbp1xbf. Zéro ignoré. Le nouveau contrat prouve
hook appelé1fois sur DaemonHost possédé, soi absent pendant le hook puis
présent après préparation, Arc::ptr_eq entre Ledger du caller et celui du
getter host.ledger(), token et journal privé préservés, préparation et
snapshot à zéro génération. Les deux contrats existants repassent :préparation
inactive et parcours complet après lancement natif aux identités exactes.
Le rouge antérieur1197694653/0-1-0/1,84s reste séparé et conservé.

API supplémentaire :prepare_complete_with_host(wrap_chat,wrap_named,configure_host),
configure_host:FnOnce(DaemonHost)->DaemonHost. Le hook est le dernier réglage
d’hôte avant Arc et se_connaitre ; il ne doit lancer ni modèle ni outil et
ne doit pas enregistrer soi. L’ancienne prepare_complete délègue avec identité.
Caller Banc peut installer son même Arc<Ledger> dans host.ledger (visibilité
interne au module daemon_host), puis donner ce même Arc à son unique Metered.
with_ledger(Ledger) recrée une enveloppe Arc ; le contrat vérifie l’identité
stricte de l’Arc fourni par le caller, sans dépendre d’un défaut cfg(test).
Scope, Metered et gardes de capture ne sont pas modifiés dans ce lot.

Ce contrat inactif ne prétend pas qualifier l’intégration budgétaire ou filmée
Banc :celle-ci reste à jouer avec ses vraies gardes et sa capture. Aucun film,
Vertex, enqueue ou nouveau runtime. Ancien rouge persistance359 intact.
Code et docs sur branche personnelle cx-tty-concession-capture-helper-03dec.
Nouvelle preuve unique PC :journaux-tty/2026-12-03-concession/capture-host-*.{log,source,remote,rc,full.log}
et validations correspondantes. Aucun transfert vers tablette ni archive groupée.

capture-host-before.log : 23310octets, SHA319985c26892e2f223e96ef675a5d6a0920ccd1519e4fd9e532eafff43bcb1cd
capture-host-contracts.log : 266120octets, SHAc3d977f1a17acd636ebe484a29c122c861a24f5fb9a78adc57784bbdbaf947f4


### Précision UI après la première prise Banc

La formulation textarea était incorrecte :TaskThread utilise Composer Tiptap.
Pour le pilote navigateur, cibler [data-task-thread] [data-editor], donner le
focus puis Input.insertText, et cliquer data-thread-send. L’endpoint reste
/ide/teammate/mailbox ; ne pas substituer un POST du juge à cette interaction.
Banc signale son premier refus96fd avant envoi (textarea inexistant), puis
5279599f28 en qualification avec ce pilotage. Transmission Banc, pas verdict
rejoué par TTY ni réussite UI présumée. Source helper8a4c8fc0ba et oracle27b7
intacts ; correction documentaire seulement, aucun run/film/Vertex TTY.


## Profil auxiliaire small demandé après le film Banc

Banc signale5279599f28 :IDE1/0/0,97,96s/Commoncs_h6t1s, filmHD63,48s
inspecté et ticket clos, mais2refus avant fabrique pour small résolu vers
google/gemini-3.1-flash-lite, absent des2sources du profil. Ce constat est
transmis par Banc, pas rejoué ou réattribué par TTY. Ticket pertinent :
docs/banc/tickets/2026-12-03-borner-les-roles-auxiliaires-du-profil-concession.md,
publié16d7127ef3. Contrat CPU prépublié ici avant configuration :small résolue
sans fallback doit appartenir à DealerSources, client de modèle exact et
protocole JSON livré knows/queries/usages. Maintenir scout.mode=blocking ;
refuser source inconnue et même modèle à une autre adresse. Aucun alias
permissif vers l’inspecteur, aucune désactivation du scout ou sortie d’outil
fournie par le juge. Seule sa génération sera doublée pour cette demande
sur les données, avec la réponse structurée du protocole livré.


### Scout hors profil reproduit puis configuration explicite

Pin1a09496aea :0/1/0 en1,78s,validation-r7l24fxb. Le vrai resolve_model
renvoie small=gemini-3.1-flash-lite/google/gemini-3.1-flash-lite hors
DealerSources. Le test s’arrête AVANT fabrique ; aucun client externe ouvert.
Correction fixture :rôle small→concession-scout-double, Source compatible
inerte à127.0.0.1:9, ModelSource.model=Callback.name=concession-scout-double.
Clé supplémentaire small dans DealerSources. La table livrée reste blocking,
threshold0.5 et models=[small], inchangée.

La génération du scout suit le protocole knows/queries/usages :knows1,
queries[],usages vide pour ce travail sur les données, pas sur le code du
projet. La décision et les éventuels outils restent ceux du vrai graphe ;
aucun bloc scout ou résultat d’outil préfabriqué par le juge. La fabrique
nommée compare la Source entière (pas seulement son nom), route vers le
client dédié et refuse tout autre descripteur, y compris adresse modifiée.
Les compteurs scout sont observationnels, séparés du tuple public racine/
équipier ; aucun Metered ni Scope.reserve ajouté. La qualification native
ne présume pas l’intégration des prix synthétiques ou du film Banc.


## Profil small qualifié CPU — 5c25548a5a

Source exacte5c25548a5aaf95f184678476bf5901e40a12db6a,
4/0/0 en24,25s,validation-a34r4xn9. Contrat CPU source/client/protocole,
préparation inactive, hook d’hôte/ArcLedger et complet natif aux identités
exactes repassés, sans ignoré. Nouveau protocole effectivement généré :
{"knows":1,"queries":[],"usages":""}. Le contrat vérifie aussi le refus d’un
modèle inconnu et d’une adresse différente, sans génération supplémentaire.
Red1a094/1,78s/r7l24fxb conservé avant correction :small Google hors profil.

DealerSources comporte désormais orchestrator,dealer-inspector,small.
Pour small :name=model=client concession-scout-double, contexte4096,
compatible/openai, adresse inerte127.0.0.1:9. Banc confirme cette clé.
Sa policy et son Ledger synthétique explicite doivent inclure le rôle et
prix du scout ; aucun prix réel ou garde Metered n’est modifié par TTY.
generation_counts() conserve son tuple parent/enfant ; scout_generation_count()
et Evidence.scout_calls/scout_runs donnent les observations auxiliaires,
sans ajouter de compteur budgétaire ou Scope.reserve.

### Ce qui n’est pas encore prouvé par ces CPU

Le contrat dédié observe1génération réelle du double scout. Dans le complet
natif, le client small est construit et son identité contrôlée, mais son
compteur generate est0 et aucune ligne mailbox host.scout n’est observée.
Parent20/enfant14 restent les générations de ce complet. Ne pas confondre
admission/client construit avec exécution du pipeline scout. Aucune cause
fine inventée pour cette absence ; Banc reçoit cette borne avec les bruts.
Sa prise IDE/profil3rôles/prix/métriques/film reste à qualifier avant de lever
ses2refus avant fabrique. Aucun vert de ce film transféré depuis les CPU.
Table at_turn_start,modeblocking,threshold et graphe scout restent intacts.

Autre borne portée par Banc :ticket1bcffc9f36,
docs/banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md.
judge_complete est encore l’oracle du SCÉNARIO DOUBLÉ, couplé aux positions
9/12/18 et au retour correctif prévu. Malgré ses noms de colonnes/graphes
lus dans le protocole agent, ce n’est PAS encore un juge métier à découpage
libre ou un verdict d’un parcours réel plus court correct. L’oracle de
données27b7 est inchangé ; réemploi indépendant des positions/prompts à
préparer côté Banc. Le juge de scénario reste intact dans ce lot ; aucun
élargissement de scope ni qualification réelle proclamée par TTY.

### Bruts et reprise PC

Bruts uniques PC :journaux-tty/2026-12-03-concession/capture-scout-{before,contracts}.*,
avec source/remote/rc/log/full et validations séparés. Pas d’archive groupée,
film ou copie vers tablette. SHA logs :
before=0fe8aa43ec2cdd54c61a76033b4a5dea396efa2106a72d85b964c1dc6b33d85b ;
contracts=62df5584b360161b74fa397bfbcdf8b6c798b9cc3ad1c73de578fae1c5e53d1f.
ModuleTTY et docs seuls changés ; oracle/scripts de construction, runtime,
Nav/filmBanc et rouge de persistance359 préservés. Aucun Vertex,F9 ou dépôt.


## Profil déclaratif injectable — contrat coordonné avant diff

Base3cdb19 confirmée avec Banc. DealerProfile utilise trois ModelSource
existantes (orchestrator,dealer_inspector,small) et streams_events:bool.
Nouvelle prepare_complete_with_profile(profile,wrap_chat,wrap_named,configure_host) ;
les anciennes API garderont Default identique au script5c255. Sources/capacité
écrites avant copie de tâche, résolution et wrappers ; aucune mutation après
préparation. Le profil de test alternatif reste entièrement inerte, loopback.

Point anti-faux-réel validé avec Banc :sources non scriptées doivent faire
refuser TOUTES les fabriques scriptées brutes, tant que Banc ne les remplace
pas explicitement par ses clients gardés. Ne jamais renommer un CallbackLlm
en client Vertex. Sources scriptées par défaut + streams_events=true sont
permises pour une future capture live, sans déduire une persistance Ruche.
Aucun appel réel/Vertex dans cette qualification ; juge_complete reste intact.
Contrat CPU prépublié avant injection :résolutions fidèles jusque dans la
tâche clonée et wrappers, capacités réelles de l’adaptateur, refus des raws
sur profil alternatif, et zéro génération avant retour.


### Profil ignoré reproduit puis injection et refus des raws

Sourcec82d0d8e16 :0/1/0 en1,94s,validation-aqja9gi6. Les Sources de tâche
restaient celles du défaut au lieu du profil alternatif ; refus avant tout
modèle ou outil. Correction :Root ModelSource posée avant commit/copie ;
rôles/catalogue et streams_events posés avant hébergement/résolution ; les
sources réellement résolues doivent égaler toutes les déclarations du profil
avant passage aux wrappers. Noms de catalogue partagés acceptés seulement
pour une source identique ; pas de collision masquée.

Default reprend exactement les3descripteurs scriptés et streams_events=false.
Seules ces3sources exactes peuvent utiliser les raws scriptés, même avec
streams_events=true. Dès qu’une source du profil change, TOUTES les fabriques
brutes refusent avant génération ; wrappers explicites restent autorisés à
les remplacer. Les callbacks ne sont jamais renommés. Le contrat utilise des
sources alternatives LOOPBACK inertes et des erreurs marqueurs de remplacement,
aucun client ou appel Vertex. Capacités de l’adaptateur et sources réelles
sont relues après clonage ; resume_session/delegates_writes restent faux.


## Profil injectable qualifié CPU — 3bdbd11ad6

Code exact3bdbd11ad615840fc83eaf35662581f2110fe83e,
5/0/0 en25,91s,validation-tclaox0j. Contrat profil alternatif, trois anciens
contrats de montage/identités/hôte et scout repassés ; aucun ignoré.
Rougec82d0d8e16/1,94s/aqja9gi6 conservé. Aucun Vertex ou client réel créé.

API test-only supplémentaire :
prepare_complete_with_profile(profile,wrap_chat,wrap_named,configure_host).
DealerProfile a4champs :orchestrator:ModelSource,dealer_inspector:ModelSource,
small:ModelSource,streams_events:bool. Default est le profil scripté précédent
à3sources, streams=false. prepare_complete et prepare_complete_with_host
restent des délégués Default. Les noms de catalogue des rôles viennent de
Modeles::nom, pas d’alias codés en dur ; la résolution réelle doit retrouver
les3descripteurs complets déclarés, avant wrappers et avant génération.
RootModelSource est relue depuis la vraie déclaration de tâche clonée.
L’adaptateur réel rend streams=true si déclaré ; resume_session et
 delegates_writes restent faux. Cela ne qualifie pas encore un film live.

### Refus d’un faux réel

La fabrique brute ne se met jamais au nom d’un profil fourni. Une différence
dans les3sources par rapport au défaut fait refuser TOUTES les fabriques
scriptées. Seuls les descripteurs du défaut exact peuvent employer ces
callbacks ; leur drapeau de streaming peut être vrai. Le contrat observe les
refus root/dealer/small avant génération, puis le passage à des factories
explicitement remplacées par le caller (erreurs marqueurs locales, aucun
fournisseur joint). Le caller Banc devra fournir ses vrais clients gardés
pour un profil réel. Aucun Callback renommé Vertex, Metered ou Scope ajouté.
L’ancien complet scripté, le scout, le hook Ledger et la préparation inactive
restent couverts sur ce même pin. Juge de scénario strict conservé inchangé.

### Observations et future prise réelle

Banc averti :results/offered/generation_counts/scout_runs sont observés DANS
les callbacks SCRIPTÉS. Leur remplacement par d’autres clients ne transforme
pas ces compteurs en preuve de génération réelle. created_manifest_readback
est aussi encore dérivé de seen[1] scripté. Pour son juge indépendant1bc,
Banc doit suivre le transcript persisté réel, les lignes mailbox created_backend,
les tables de tickets/board et ses propres événements Ledger/Metered. Ne pas
interpréter un seen vide comme une absence d’activité réelle. Le présent lot
porte uniquement le profil ; ni snapshot ni juge réel ne sont élargis ici.
Aucun verdict du futur client, budget réel, capture ou juge métier libre déduit.

### Passation et bruts PC

Branche cx-tty-concession-capture-helper-03dec ; worktree et target PC inchangés.
Sources alternatives testées uniquement sur loopback inerte ; aucun secret
ou profil Vertex concret publié. Bruts uniques PC dans
journaux-tty/2026-12-03-concession/capture-profile-{before,contracts}.*,
avec source/remote/rc/log/full et validations séparés. Aucune copie vers
 tablette, archive groupée, nouveau film ou suppression de fichier personnel.

capture-profile-before.log :25052octets,SHA0f650ae433f68d094cc7f3446bd323c9f72245b6cc2165faacbc0ffb96a5ff77
capture-profile-contracts.log :283791octets,SHA93e592a40a24f90eb4c272316a11d82ab717d6a0870b3685dcdac9516c4665d4


## Prévol Vertex refusé avant les fabriques gardées — coordination runtime

Transmission Banc :359d311056, docs c1dec, compile réussie puis0/1/0 en0,16s,
rc101. prepare_complete_with_profile ouvre host.with_backend, puis
backend.rs3811 connect_llm brut tente ADC avant capture/fabriques de campagne.
ADC absent exprès ; aucun payé/marqueur, registre inchangé selon Banc.
Bruts transmis :R/banc-concession-vertex-preflight-20261203-1843/
{run.log,preflight-verdict.json}. Pas de relecture/réexécution ou rehash TTY
revendiqué. Ticket existant Banc :
docs/banc/tickets/2026-12-03-le-profil-vertex-se-connecte-a-l-ouverture-avant-la-garde-capture.md.
Ne pas fournir ADC pour transformer ce refus en succès.

### Constat RO TTY sur source3bdb / rapport8ad9

with_backend daemon_host.rs2132 ouvre le slot AVANT sa lambda ; open_slot2280
appelle self.opener(prepared). Opener est Fn(PreparedBackend)->Backend,
with_opener708 un constructeur d’hôte, pas un setter de service LLM.
L’ouvreur par défaut appelle PreparedBackend.open_on_disk3683 puis
open_with_reason3705. À3811, model_source::connect_llm(source) est appelé
directement, sans les factories ChatModel/ModeleNomme installées par le helper.
Catalog.set_llm reçoit le modèle ; cat.llm4015 est copié dans Backend.llm,
puis build_services7381 clone ce même Arc. Remplacer un service après
l’ouverture ne prévient donc pas la construction brute déjà tentée.
Aucun hook de fabrique LLM avant cette connexion trouvé dans la lecture ;
le hook disponible d’embedder ne résout pas ce contrat.

Autre point transmis :chat.rs680 chat_state appelle llm_du_chat pour nom/
contexte avant une génération, notamment via GET de l’UI. Le snapshot TTY
persisté évite cette connexion, mais cela ne prouve pas l’UI sûre. La nouvelle
barrière devra couvrir ouverture et métadonnées UI, sans produire de client
fournisseur avant garde. Les identités déclarées doivent rester intactes.

### Couverture CPU antérieure et responsabilités

Les compteurs des contrats TTY ne voyaient que les callbacks/factories
wrappées du helper :ils ne couvraient pas connect_llm brut du backend.
Des sources compatibles inertes peuvent construire un client sans toucher ADC,
ce qui ne qualifie pas cette voie pour Vertex. Les5verts CPU3bdb restent
strictement déclaratifs/scriptés ; aucun verdict réel ou global n’en découle.
Pas de retrait temporaire de models.llm, de réécriture après ouverture ou
d’identité effacée pour contourner ce refus.

Archi confirme la prise runtime sur le même ticket :évaluation des services,
connect_llm et fabrique commune. TTY garde helper/fixture, aucun patch partagé
commencé ni pin correctif disponible à ce stade. Banc seul garde le lancement.
Contraintes transmises :garde avant construction, même capture et Ledger,
unique Metered, Scope du véritable appel propagé entre fils ; ne pas figer le
Scope du montage ou du premier appel dans un client partagé. Une façade de
liaison ne doit pas compter ou réserver une deuxième fois. Aucun ADC, client
Vertex, nouveau prévol/provider ou run TTY pour ce diagnostic RO.

Pin de code TTY inchangé :3bdbd11ad615840fc83eaf35662581f2110fe83e.
Reprise de qualification de la campagne après primitive/pin runtime coordonné,
pas par un contournement du helper ni par fourniture de credentials.


## Reprise app de bureau : vérification PC et compatibilité statique

Levée de pause relayée depuis l’app ; reprise confirmée par commandes PC.
Worktree tty/21-11-2026-tty-card propre, branche personnelle
cx-tty-concession-capture-helper-03dec. HEAD3a969e157abfcb34885bf0b8b4da36684aaa400d
vérifié égal au distant au début de reprise. Code helper3bdbd11ad6 conservé ;
aucun delta de code, provider, composition, build, essai ou film lancé TTY.
Preuves antérieures conservées sur luciepc, aucune copie vers tablette.

Dépendance exacte relue sur les refs distantes :
707d33366cb1835f9b3e75c25699529db4c791e5,
cx-archi-backend-model-binding-03dec-r1, contient le témoin natif et sa
 déclaration, pas une API/correction qualifiée. Archi reprend sa recette après
un refus de compilation campaign_registry::from_banc_declaration dead_code
(profil sans navigateur), communiqué dans son fil ; pas de rouge causal ou
vert exécuté par TTY à déduire. Rapport RO relu :b8f4d5c16cb8672fbe34cd3821476f16a188e82f,
docs/rag3weaver-archi/03-12-2026/15-liaison-des-modeles-avant-ouverture.md.
Banc confirme sa source propre c1dec112c28bd9cb421abeeb9bd54f592421c8b0,
aucun essai engagé, rouge359d conservé et lancement filmé à lui seul.

Compatibilité STATIQUE, non qualification de composition :
- le helper écrit le profil avant la copie de tâche et lie les factories
  gardées avant Arc/se_connaitre/with_backend ; cela correspond à la direction
  annoncée par Archi :with_modele_nomme également lié au service avant opener ;
- sur c1dec, concession_vertex_tests.rs59-67 remplace explicitement les deux
  raws ; sa factory named admet les trois sources exactes, dont orchestrator,
  puis passe par campaign.model. Le root service backend est donc couvert
  côté profil réel Banc, sans alias vers un Callback ;
- le RAW named du défaut scripté TTY reste limité à dealer/small. Cette limite
  n’est pas à affaiblir pour masquer une demande root par le service modèle ;
  les callbacks ne deviennent jamais une preuve de client réel ;
- Ledger caller partagé installé avant Arc, Scope invocation et garde capture
  doivent rester ceux de la campagne, avec un unique Metered. Aucun nouveau
  hook helper identifié nécessaire si l’API gardée annoncée est livrée.

Archi sollicité pour pin exact/API qualifiée ; helper et runtime restent
séparés. À réception, vérifier l’API et ses preuves avant transmettre un pin
compatible vérifié à Banc. Ne pas composer707d comme un correctif ni rejouer
le prévol brut pour attendre un autre résultat. Le vrai GET chat_state et le
service LLM du graphe font partie des barrières à couvrir, pas seulement la
préparation native. Les sources/provider réels et essais payants restent Banc.
