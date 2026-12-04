# Cibles attachées : témoin minimal avant diagnostic produit

Ticket existant orchestration2026-12-04-rechercher-un-depot-attache-depuis-le-parent.md,
contrat800c948947 et précisionda4022b65f. Copie du ticket exact portée dans ce lot,
branche orchestration INCHANGÉE. Base masterd5beef3300d43ff3155ad9dcd2a75409dd3e7bda.

## Portée de cette première exécution

Un seul témoin de lib, vrais hôte/tâche et deux dépôts git TempDir homonymes,
chacun son marqueur. Parent atelier non indexé et vide ; fixtures hors de son
workspace donc absentes de la copie de tâche. Faux CallbackLlm uniquement,
pas de fournisseur, service partagé, fichiers utilisateur ou déploiement.
Capture du catalogue effectivement offert et de chaque reçu rendu au modèle.
Le modèle lit context.target dans list_worktrees, cherche en mode indexed,
ouvre src/lib.rs lignes3..5 de la cible reçue, puis demande une cible inexistante.
Les juges contrôlent identité effective, absence du marqueurB et refus étranger.
Aucun correctif runtime/outil/gabarit avant le résultat ; seulement fichier test
et déclaration cfg(test). Arrêt au premier rouge, aucune relance automatique.
Le test ne prétend PAS qualifier les handles détenus/révocation/reprise de tâche.

## Composition déjà lue

- HostedInvocations résout target.kind=backend/id exact, refuse vide/inconnu/
  ambigu/auto-invocation, transmet view, politique lecture et domaine identique,
  et rend metadata.invocation.target (backend effectif). Ce n'est pas un handle
  persistant détenu par une tâche, ni un catalogue d'autorisations par tâche.
- Atelier search_code expose context requis ; list_worktrees renvoie le contexte
  dans sa réponse textuelle. Ce listing peut reprendre un index arrêté : ce
  n'est PAS la découverte pure de métadonnées promise par le nouveau contrat.
- Vues tâches/session : vue active et ensemble admis contrôlés ; elles désignent
  la couche/worktree de lecture, distincte de l'identité backend. Ne pas traiter
  un idbackend comme un nom de vue ni créer un registre avant diagnostic.

## Recette minimale figée avant exécution

PC seulement, target-recherche unique via garde commune réelle (reprise du
propriétaire ancien si nécessaire), poste cpu32G/j8, SDK2589c50f du magasin,
pas de rebâti C++, profil sans features par défaut puis code/daemon/native/
token-count, un exact, timeout900s. Chaque index fixture attend au plus120s.
Source/test publiés AVANT essai, log neuf avec SHA et état propre. Si compilation,
fixture ou juge rougit : conserver la première cause et STOP, pas de fix/rejeu.

## Suites du contrat, NON écrites/NON jouées ici

Après ce premier témoin : acquisition automatique dans le reçu d'indexation,
inventaire de handles par tâche, idempotence et réouverture, homonymes/vues,
droits à acquisition ET usage après révocation. PrécisionLucie : une cible
VISIBLE au catalogue reste découvrable même SANS droit de l'ouvrir ; proposer
son ouverture à l'utilisatrice, sans acquisition ni recherche de contenu avant
accord effectif. Cible non découvrable absente du catalogue. Ce cas autorisation
figure dans la recette future, pas un blocage ajouté avant le témoin de routage.

## Complément Git du contrat, ff14c5d11c

Dès la découverte et l'inventaire : pour une cible Git, identité distante
PUBLIABLE, branche ou HEAD détachée, commit connu et si utile worktree.
Sans distant/hors Git sont valides. Lire seulement les métadonnées visibles
au catalogue, sans ouvrir la cible et sans URL de transport brute. Cette
précision complète la recette future, sans changer l'unique témoin de routage
prépublié f34b1d51717c462308d7a1081ceb4d091c057267. Les deux fixtures de ce
témoin sont Git sans distant ; leurs identités backend ne sont jamais déduites
de leur nom commun. Métadonnées complètes/accord/handles NON qualifiés ici.

## Premier passage : vert limité à A, juge d'inventaire incomplet

Source464738ce6729ebe750b2ecab7a14a7b0829ff70e :1/0/0,rc0,6,37s.
Le vrai catalogue de tâche offre context ; recherche indexée A et lecture
réelle src/lib.rs3-5, reçu backendcd1fdd17e319, refus inconnu explicite.
Mais les bruts montrent B déclaré « déjà attaché » et l'inventaire ne liste
qu'A. Ce passage NE QUALIFIE PAS deux dépôts distincts ; aucune équivalence
avec le cas utilisateur. Preuve conservée PC recherche/attached-routing-04dec-first-01,
manifest2252594eb2f2fd67df63f991b0e0c9f65ccdfb262b65cac6d8d39461f44eef69.

Avant toute correction produit, juge renforcé : exiger deux contextes dans
l'inventaire RENDU au modèle, les deux chemins et deux ids différents. Même
fixture homonyme, même tâche/index/routage, aucun gabarit/runtime partagé changé.
Cette tête est publiée AVANT essai. Si rouge, STOP ; ne pas passer à une autre
variante ni réparer l'attachement ou le test après ce premier rouge.
La variante de déclaration search_workspace reste NON ÉCRITE/NON JOUÉE.

## Premier ROUGE strict acquis — arrêt

Témoin prépublié sur fdf5cca887fa0aac83ae4388d77b74fe832bc6a3,
source propre/distant vérifié, exécuté UNE fois : 0PASS/1FAIL/0ignored,
rc101,5,86s de test. Assertion [check: two-distinct-attached-targets], left1
right2. Pas d'erreur d'import/compilation donnée comme rouge fonctionnel.
Aucun correctif ni essai après ce rouge. La variante de graphes parent reste
NON ÉCRITE/NON JOUÉE, de même que les suites handles/accord/révocation/Git.

Les bruts capturent l'offre réelle au faux modèle de la tâche, list_worktrees,
search_code indexé A, read_file de src/lib.rs3-5, et le refus explicite d'id
inconnu. search_code rend metadata.invocation.target.id=ec704b94df33,
labelcode-rag3db-essai. B n'est PAS une deuxième cible opérationnelle : son
reçu dit déjà attaché alors que l'inventaire ne porte que le chemin A. Ni
l'absence d'un marqueur B dans A ni le premier rc0 ne qualifient cette isolation.

### Chemin causal lu, sans correctif

code_tree.rs155-162 : name_of_tree nettoie le DERNIER segment de chemin et
préfixe code-. Les deux racines A/rag3db-essai et B/rag3db-essai donnent donc
code-rag3db-essai. worktrees.rs692-694 choisit racines.manifest(nom), puis
manifeste.exists() comme deja. La branche deja réutilise le Hosted de ce
manifeste (711-713), sans vérifier que sa racine est la seconde racine.
Le texte final739-742 cite cependant le chemin demandé B avec l'état du
backend réutilisé. Ce chemin explique la collision observée dans ces fixtures.
Il ne démontre PAS que le cas utilisateur parent/graphes échoue pour la même
raison, ni qu'une simple modification du nom suffit sans contrat de migration.

### Ce que les primitives existantes portent, et ce qui manque encore

- HostedInvocations : cible backend exacte et non ambiguë, couche context.view
  transmise aux arguments (argumentview explicite prioritaire), autorité en
  lecture seule et même domaine. Reçu de cible effectif acquis pour A.
- Tache::parent_session/vues/vue_active : sélection et restrictions de VUES
  héritées de la session ; parent_session dit explicitement que la tâche ne
  possède pas ces vues. juger_la_vue ne s'applique qu'aux outils déclarant
  view, insère l'active ou refuse hors ensemble. Ce n'est pas l'inventaire de
  handles backend acquis/détenus/revalidés demandé par le nouveau contrat.
- list_worktrees : catalogue global des manifestes enregistrés, pas registre
  détenu par tâche ; peut reprendre un index arrêté. Ne PAS le promouvoir
  sans changement en découverte pure de métadonnées sans effets.
- search_workspace.target désigne une ENTITÉ, atelier_search_code.context.target
  un BACKEND. La déclaration des graphes privés du ticket doit être distinguée
  du routage atelier qui a effectivement trouvé A. Aucune lecture des
  manifestes/données de l'utilisatrice ni du dépôt interdit dans cette recette.

### Preuves sur PC seulement

/home/lucied/.cache/rag3weaver-build/recherche/attached-routing-04dec-first-01/
conserve le vert borné464738 : manifeste
2252594eb2f2fd67df63f991b0e0c9f65ccdfb262b65cac6d8d39461f44eef69.
/home/lucied/.cache/rag3weaver-build/recherche/attached-routing-04dec-strict-02/
conserve le rougefdf5 : qualification.log,returncode.txt,routing-summary.json,
source-pins.json ;4fichiers435091octets, manifeste
744fc1c97fb2cc67c60910332289fe672d9f9304a520b8bac61f6fefd8381db5.
qualification.log SHA256bef2c3963c8d842ca4edb21d2bdad0fb9b18f2721155d9b23b3f6bdf150215c4.
Les JSON de synthèse sont dérivés des bruts, jamais un substitut à eux ; noms
TempDir et identités de fixtures seulement. Code test et sources gelés dans Git.

Garde commune de target réellement jouée à la première passe ; ancien owner
03-12-schedules invalidé, puis deuxième contrôle a aussi invalidé dix sorties
build.rs visant l'ancien arbre. Dépendances conservées, aucune marque fictive.
Même WT/profil conservés entre les deux essais ; poste CPU32G/j8, SDK2589c50f,
Cargo offline ; aucun fournisseur, déploiement, service partagé ou index réel
utilisateur. Après résultat : poste libre, aucune commande détenue active.
Ni check_features complet, ni navigateur, ni passe d'intégration engagés.

Prochaine décision : revoir ce rouge d'identité avec le porteur du contrat avant
le correctif ; ne pas poser un registre de handles qui masquerait la collision
et ne pas confondre nom affiché, identité, occurrence worktree et vue.

## Correctif et arrêt au premier nouveau rouge — 4 décembre, 19 h 30

**Bloquant : qualification interrompue ; aucun dépôt.** Candidat produit publié
b5b19ed34010463ec3f2e33cb89c98433aef7280, tests/critères prépubliés
929791636c. WT PC `/home/lucied/git_workspaces/recherche/04-12-2026-attached-repository-routing`,
branche `recherche/attached-repository-routing-04dec-r1`. Base toujours
master d5beef3300d43ff3155ad9dcd2a75409dd3e7bda ; fetch avant essai,
retard 0, HEAD propre et distant exact contrôlés. Aucun des fichiers de
l'orchestration n'a été changé dans sa branche : ticket complété dans ce lot.

### Changement candidat, NON qualifié

Roots résout les inscriptions par workspace.root canonique, en préservant les
manifestes personnalisés et les bases existantes. Une ambiguïté est refusée.
Une attache nouvelle réserve sous verrou une clé de stockage libre et un
libellé humain distinct ; son manifeste conserve le libellé. Les collisions de
config/base/sidecars/readers/liens pendants n'autorisent aucun écrasement.
Aucun index ni dépôt copié pour différencier deux noms. Le réemploi d'index
reste réservé au véritable dépôt principal d'un worktree Git lié.

Les résolutions index_folder/decline_index/index_offer_for, le marquage
open_branch et le contrôle atelier_peut_ecrire utilisent l'inscription
canonique, jamais la seule basename. name_of_tree reste un nom proposé, pas
une identité. Le reçu immédiat contient label/root/context.target exact,
index effectif et Git local (branche/commit/distant publiable sans transport,
credentials/query/fragment). Le listing rend la même identité. La découverte
pure sans ouverture et le registre de handles détenus/révocables restent à
faire : aucune livraison de ce contrat complet n'est revendiquée.

Archi a réservé et publié séparément le raccord de verdict 99aed72be9
(preuves f75ae425c1). Aucun de ses changements n'est composé ici. Préserver
sa capture IndexRecipient avant with_backend et son appel lancer_l_index_pour
lors d'une future union ; aucun vert Archi transféré à ce lot.

### Essai réellement exécuté et première cause

Profil SDK2589c50f identique à la recette précédente, CPU32G/j8, target-recherche
unique, garde réelle cargo_garde, offline, timeout900 sous poste. Contrôles
rustfmt de parsing et diff-check réussis, puis compilation lib de tests réussie
(--no-default-features, rag3db-native/code/daemon/token-count). Pas de service,
fournisseur réel, fichier utilisateur ni déploiement.

Le premier exact donne **0 vert / 1 rouge / 0 ignoré**, rc101, 4.44s.
A s'attache et rend son reçu : label rag3db-essai, contexte backend exact,
branche essai/commit40/distant absent et indexation réellement en cours.
La réattache A conserve référence/libellé aux assertions précédentes.
Mais mon nouveau témoin appelle `a.host.close(None, &m)` : l'API publique
exige une session et rend correctement `ok:false, unknownSession:true`.
L'assertion de fermeture échoue ligne97. C'est un défaut de harnais démontré,
pas une fermeture produit défectueuse. **STOP immédiat** : aucune correction
ni relance après ce rouge. B, la réouverture, les recherches/lectures A+B et
les quatre exacts suivants ne sont PAS atteints. Aucun vert de routage,
aucune qualification de deux identités n'en découle.

### Preuves et reprise

Tout reste sur PC dans
`/home/lucied/.cache/rag3weaver-build/recherche/attached-routing-fixed-03` :
10 fichiers / 773801 octets, manifeste SHA256
`98225ae46ce25b2ac160a23b0195eb7528aeb6bd4254e5b4db453bd2daa50ef4`.
Comprend run.sh, sources, Cargo JSON/compile.stderr, ELF hash/chemin,
qualification.log, test-1.log, rc101 et résumé à portée explicite. Les deux
preuves antérieures first-01 et strict-02 restent intactes. Le target est
conservé ; le binaire n'est ni installé ni déployé. Aucun film créé.
La commande poste est terminée, aucun de nos pilotes/tests encore actif au
relevé ; les autres daemons/services/travaux sont laissés intacts. Branche
absente de queue.tsv/log.tsv/landed.tsv lors du contrôle de fin : aucun dépôt.

Première action utile après reprise explicitement autorisée : corriger
**seulement le harnais** pour ouvrir une session fixture via open_session et
la transmettre à close, publier avant essai, puis qualifier sur tête propre
exacte avec nouveaux journaux et arrêt au premier nouveau rouge. Ne pas
contourner check_session ni modifier le runtime partagé pour faire passer le
témoin. Ensuite seulement qualifier B/réouverture et les recherches/lectures
sur les deux références, puis les juges purs encore non joués. Ticket ouvert.

## Reprise autorisée du seul harnais : exact vert — 4 décembre

Correction publiée et distante vérifiée AVANT essai :
`f11d4c9a47f48b3ccbf5d4b415b969c81c5e462c`. Seul changement Rust depuis
331608447e : ouvrir une session fixture via open_session et fournir
Some(&session) à close (2 lignes ajoutées/1 retirée). Contrôle de session du
produit INCHANGÉ, pas de nouveau correctif runtime. Les rouges antérieurs
restent conservés et distincts.

### Contrôle demandé et résultat réellement acquis

Une seule exécution de l'exact, sur tête propre f11d4c9a47, même profil
CPU32G/j8/SDK2589c50f/target-recherche/garde réelle, offline, timeout900 sous
poste. Compilation réussie ; **1 vert / 0 rouge / 0 ignoré**, rc0, 12.72s.
Bornes du journal PC : BUILD_START19:36:33/DONE19:37:32 (heure de Paris).
ELF SHA256 `9e8613e76b2e9340f35b7b3742cf504a3cbf1125e9e2f9ef0ec6a980604698ce`.
Ce vert est celui de cet exact, pas une passe globale ni un verdict pousseur.

Les deux reçus immédiats rendent des références distinctes :
rag3db-essai → backend ca2129ff008c ; rag3db-essai (1) → backend 1a673a02b37e.
Ces identifiants sont propres aux fixtures de CET essai, pas des références
utilisateur persistantes à reprendre. Chaque reçu porte racine, état réel
et Git local (branche essai, commit connu, distant absent). Réattache et
fermeture/réouverture de chacun conservent référence/libellé, et les octets du
manifeste sont contrôlés inchangés. Le listing effectif donne deux contextes
distincts. La tâche réelle du parent non indexé utilise les outils offerts :
list_worktrees → search_code → read_file, puis même suite pour B, et recherche
d'une cible inexistante refusée. Deux accords lecture fixture réels sont pris
avant son tour. Chaque recherche indexed rend le bon marqueur et le bon
backend ; chaque lecture rend ses trois lignes, sans le marqueur de l'autre.
La cible étrangère ne rend aucun contenu. Aucun fournisseur réel, Sairen,
index utilisateur, service partagé ou déploiement.

### Preuves, limites et prochain travail

Dossier PC exclusif :
`/home/lucied/.cache/rag3weaver-build/recherche/attached-routing-session-04`.
10 fichiers / 1436143 octets, tous réempreintés après manifeste ; SHA256 du
manifeste `dcadbbc81ee81d669921a16861eeed9db5e52b49ee129f255a8299276da2ccef`.
Bruts test-1.log, compile.stderr/Cargo JSON, pilote exact, source/ELF SHA,
qualification.log/rc0 et résumé. Aucun journal antérieur réécrit. Target et
worktree préservés, aucune copie vers tablette, aucun binaire installé.
Commande poste terminée et verrou rendu. Aucun autre exact lancé.

**Bloquant pour livrer le correctif complet :** les quatre juges purs encore
non joués (ancien manifeste/marque, sidecars, deux worktrees Git liés,
assainissement distant), la qualification plus large et la revue restent à
faire sous autorisation appropriée. Les contrats du registre de handles
(tenue par tâche, acquisition/révocation/reprise) restent séparés et ouverts.
Le raccord Archi n'est pas composé, aucun de ses verts transféré ici.
**Non bloquant pour ce témoin :** le distant absent est volontaire et valide
sur ces deux dépôts locaux ; cela ne qualifie pas les autres formats Git.

Aucun dépôt/enqueue : branche absente de queue.tsv/log.tsv/landed.tsv au
contrôle de fin. Aucun rejeu/redépôt après ce vert. Première suite utile :
revue du candidat produit b5b19ed340 avec ce reçu de qualification bornée,
puis arbitrage des juges restants et de l'union avec le raccord Archi.

## Revue bornée du candidat b5b19ed340 — 4 décembre

Reprise sur tête propre39966124492f91875c3e4b2efd2238474d099b1f.
Contrôles existants lus AVANT leur exécution : code_tree_identity_tests.rs et
identity_receipt_tests dans daemon_host/worktrees.rs. Relu le diff candidat,
les résolutions des appelants (attache, offres/refus/index, réemploi du dépôt
principal, marque d'écriture) et le reçu/listing. Pas d'édition produit.

**Bloquant P2 — distant SCP sans utilisateur :** worktrees.rs32–42,
notamment retour anticipé ligne34. `git.example:org/server.git` est un
transport SCP valide avec utilisateur SSH implicite. Le manuel git-fetch(1)
installé autorise [user@] facultatif. Or Url::parse reconnaît git.example
comme schéma (parser.rs404–418 de url2.5.8 accepte le point). La branche
« schéma non http/https/ssh/git » rend None immédiatement ; le repli SCP39–43
n'est pas atteint. Le reçu perd donc l'identité distante publiable au lieu
de rendre git.example/org/server. Constat statique, PAS une reproduction
native ni un nouveau test joué. Le juge existant ne couvre que SCP avec
`git@`, ce qui explique son vert malgré cette lacune. Réserve inscrite au
ticket existant avant tout futur correctif ; aucun fix dans cette reprise.

**Non bloquant dans ce périmètre :** canonicalisation des occurrences,
ancien chemin custom.json conservé, labels séparés des clés de stockage,
marque d'écriture rattachée à l'inscription exacte et absence de copie pour
résoudre une collision sont cohérents à la lecture et avec les témoins
bornés. Le listing continue de reprendre des index/ouvrir des backends et
lit Git sur la racine déjà attachée : il ne faut pas le vendre comme le
catalogue pur sans ouverture du contrat complet. Cette limite reste explicite,
comme les handles détenus/révocables et le raccord Archi non composés.

## Quatre juges restants : un passage chacun — 4 décembre

Exécution sous poste CPU32G, cap180s. Aucun Cargo/compilateur : ELF précédent
SHA2569e8613e76b2e9340f35b7b3742cf504a3cbf1125e9e2f9ef0ec6a980604698ce
réempreinté sous poste, source Rust3996612449 vérifiée identique à f11d4c9a47,
SDK2589c50f exporté pour ce binaire. Aucun rejeu du témoin à deux racines.

- Ancien manifeste personnalisé, alias canonique, refus d'ambiguïté et marque
  d'écriture non transférée : **1/0/0**.
- Sidecar readers existant et lien pendant de config non écrasés : **1/0/0**.
- Deux vrais worktrees Git privés du même dépôt, inscriptions distinctes :
  **1/0/0**,0.01s.
- Distant HTTPS avec secrets/SSH/SCP avec utilisateur et refus file/local :
  **1/0/0** (cinq entrées dans un seul juge).

Total de cette reprise : **4/0/0**,rc0, aucun juge joué deux fois. Tous restent
CPU/fichiers/Git TempDir ; ils ne rouvrent pas de base utilisateur ni de
moteur natif. Le test worktrees ne qualifie pas le clonage/recalcul d'index,
le test sidecars ne parcourt pas tous les types de fichiers de base. Avec
l'exact précédent f11d4c9a47, cinq fonctions distinctes ont désormais un vert
borné sous le même ELF ; aucun F9/union Archi/dépôt/accès Sairen.

Preuves PC exclusives :
`/home/lucied/.cache/rag3weaver-build/recherche/attached-routing-pure-05`.
11 fichiers /6031octets, manifeste SHA256
`d9daa466db68c158459bb14e8a629d925083a5e890f96f03815cde7f05de6261`,
réempreinté11/11. Bruts quatre logs, pilote, rc, pin source/ELF et revue
statique review.json séparés. Dossiers antérieurs intacts, poste rendu,
worktree/target conservés. Prochaine action utile : arbitrer/corriger le
point SCP avec un témoin rouge prépublié, avant toute qualification élargie.
Aucun correctif ni essai supplémentaire autorisé ou lancé dans ce tour.

## Réemploi du reçu par ED — source et réserves

Point relayé par C7 à ED après son rouge e5efa72a38. Recherche n'a envoyé
aucun message interfil supplémentaire. Source produit b5b19ed340,
`extension/rag3weaver/src/daemon_host/worktrees.rs::target_receipt` :
label vient du manifeste attribué ; root est la racine canonique réelle ;
context.target.kind/id est la référence backend exacte ; index est son état
effectif ; git.remote est l'identité distante assainie ou null, git.branch
la branche ou null, git.commit le HEAD connu ou null. Hors Git, git=null.
HEAD connu n'est pas commit indexé. Ce JSON se trouve actuellement dans le
texte `Reçu : ...`, pas dans le payload ui de carte. Le champ manifest de
la carte vise la configuration ; repo est l'id backend ; titre n'est pas
une identité racine et ne suffit pas pour deux homonymes. Aucun client ne
doit reconstituer root depuis ces champs ni inventer un distant absent.

Réserves documentées au ticket avant le nouveau témoin : Recherche garde
résolution, racine, libellé, public_remote/target_receipt et inscription dans
attach_with ; ED garde carte/projection et témoin DOM ; Archi garde suiveur,
destinataire/verdict et capture avant ouverture. Toute évolution partagée de
carte_si_avance reste à coordonner : aucun diff de ce bloc, suiveur ou union
appliqué ici. Le reçu existant n'est pas le registre complet de handles.

## SCP sans utilisateur : rouge isolé observé — 4 décembre

Témoin prépublié au SHA exact
`1e5dd2fe735c0954aa1dcdcf768f2b4a27cce67d`, distant vérifié avant essai.
Aucun changement produit : seulement nouvelle fonction de test et ticket.
Un exact, sous poste CPU32G/j8/SDK2589c50f/target-recherche/garde réelle,
cap900s. Compilation réussie ; **0 vert / 1 rouge / 0 ignoré**,rc101,0.01s.
Aucun rejeu ni correctif après ce premier rouge.

Le juge conserve AVANT la première assertion rouge :
- HTTPS synthétique avec credentials/query/fragment et SCP avec utilisateur,
  tous deux rendus git.example/org/server sans les quatre secrets factices ;
- refus de file:// et chemin local ;
- dépôt Git TempDir initialisé localement, commit vide, branche fixture,
  origin=git.example:org/server.git. Aucun fetch/push/transport réseau ;
- appel de public_remote sur la chaîne puis de target_receipt sur ce dépôt,
  collecte commune brute AVANT les assertions de résultat attendu ;
- branche/commit40/état « pas ouvert », aucun backend ouvert dans l'hôte,
  absence des secrets factices dans le reçu.

Brut `SCP_WITHOUT_USER_OBSERVED` : **direct=null ET receipt.git.remote=null**.
La première assertion `[scp-without-user: string]` attend
Some(git.example/org/server) et reçoit None. L'assertion finale relative au
remote du reçu n'est donc PAS exécutée, mais sa valeur null est déjà capturée
avant l'échec. La réserve P2 de revue est ainsi reproduite sur chaîne et
reçu réel de métadonnées Git, sans ouverture de base/index ni modèle appelé.
La cause reste le retour anticipé sur schéma URL reconnu mais non admis,
qui court-circuite la reconnaissance SCP sans utilisateur. **Bloquant avant
livraison**, ticket ouvert, aucun contournement de l'assainissement.

Preuves PC exclusives :
`/home/lucied/.cache/rag3weaver-build/recherche/attached-routing-scp-red-06`.
10 fichiers /765451octets, manifeste SHA256
`b82c2302b07d444ff6a7a255e1795a54d2e0de4e276edea167ca4e9ea6933eea`,
réempreinté10/10. Bruts contrôles+observation+premier échec dans test-1.log,
Cargo JSON/compile.stderr, pilote/source/rc/ELF SHA et résumé séparé.
ELF SHA256 `586ebcdfda8921ed1cbf86b2b3cfae24880981b2942aaf22d92e33954c7c2ba6`.
Anciens dossiers de preuve inchangés. Poste rendu, worktree/target conservés,
aucun Sairen, fournisseur, index utilisateur, déploiement, union Archi, F9 ou
dépôt. Première suite : correction bornée du parseur après reprise autorisée,
en gardant contrôles d'assainissement et nouvelle preuve rouge intacte.

## Correction SCP bornée et deux exacts verts — 4 décembre

Contrôles prépubliés7a74249b42, puis correctif produit exact
`ed118b2c7f0c9b2dfe47f4f61cdbd2bbec6f7c11`, poussé et distant vérifié avant
exécution. Diff produit depuis7a : uniquement public_remote dans worktrees.rs.
Aucun changement carte, suiveur, résolution de droits ou autorité.

La reconnaissance distingue les URI admises des autorités SCP. Une forme
scheme:// non admise ne reçoit jamais de seconde interprétation. Sans user@,
il faut un hôte DNS pointé valide ; les alias nus tels custom:org/server,
indistinguables d'un schéma opaque inconnu, restent refusés. Une forme DNS:
chemin est interprétée selon la grammaire Git, sans fetch. Autorités invalides,
chemins locaux/Windows, contrôles et chemins ressemblant à des credentials
malformés sont refusés ; userinfo/query/fragment ne sont pas publiés. Cette
politique bornée ne revendique pas tous les alias SSH/IPv6/remotes possibles.

Après compilation, un passage de l'exact prépublié SCP : **1/0/0,0.01s**,
puis seulement parce qu'il est vert, le juge existant d'assainissement étendu :
**1/0/0,0.00s**, vingt cas synthétiques. Total **2/0/0,rc0**, même source,
poste CPU32G/j8/SDK2589c50f/target-recherche/garde réelle, cap900. Aucun réseau
dans les tests, modèle appelé, base/index/backend ouvert ou donnée utilisateur.

Brut commun du premier exact : direct=git.example/org/server ET
receipt.git.remote=git.example/org/server ; branche/commit/état « pas ouvert »
conservés. Cette fois les DEUX assertions d'identité sont atteintes et vertes.
Contrôles d'absence de secrets et refus file/local gardés. Le juge de vingt
cas couvre aussi ftp/custom.protocol://, file: et alias opaque, chemins
relatifs/absolus/Windows, faux // d'autorité, labels DNS invalides, chemin vide
et contrôle dans le chemin. Le rouge scp-red-06 reste inchangé.

Preuves PC :
`/home/lucied/.cache/rag3weaver-build/recherche/attached-routing-scp-fixed-07`,
11 fichiers /764155octets, manifeste SHA256
`657a80089edd05526f53e95f540ea40cc659322ac8e15113d03a6c93497f012d`,
réempreinté11/11. ELF SHA256
`acb23f91deb36e0516aae8173642af6e5365aa4e68206bef1ac42c69e9731961`.
Ce sont les deux seuls exacts de cette reprise ; anciens verts et rouges
restent historiques. Aucun F9, union Archi, dépôt, Sairen ou déploiement.
Poste rendu, worktree/target conservés. Réserve P2 SCP levée dans ce périmètre
ciblé ; ticket principal encore ouvert, aucune qualification générale déduite.

## Avis de réservation ED4d3a50ab88 à relayer par C7

**Non bloquant / accord sur la réservation limitée :** ED peut réserver
carte_si_avance pour signature et construction du payload de transport,
champ proposé `identity` = label/root/context.target/git. index/compteurs
restent séparés. Pas de second calcul Git, pas de dérivation de root depuis
manifest/repo/titre, pas de capacité acquise par affichage. Recherche conserve
producteur/assainissement/résolution et capture UNIQUE dans attach_with,
partagée entre texte et carte. ED conserve projection IDE/témoin DOM et TTY
sa projection ; Archi conserve suiveur/destinataire/verdict. Aucun de ces
raccords n'est implémenté dans cette reprise SCP.

**Bloquant pour la composition complète du raccord :** convenir avec
Recherche/Archi du stockage et de la provenance de l'instantané d'exécution
que show_progress et la relecture doivent retrouver après changement de
branche. Une relecture Git courante ou un état React ne remplace pas cette
identité d'exécution. Cet avis n'accorde ni l'édition du suiveur par ED,
ni une union automatique, ni la qualification des parcours après rechargement.
Avis consigné avant correction dans le ticket au pin7a74249b42 ; C7 peut le
relayer sans message interfil supplémentaire de Recherche.

## Projection canonique indépendante de l'état hôte — contrat7edfec1f89

### Point d'appel disponible et responsabilités

Produit exact qualifié : `d433b7aa9cd6b474a5e9b5692c58e7b12898baaa`,
branche `recherche/attached-repository-routing-04dec-r1`, WT PC inchangé.
Le producteur précédent ne suffisait pas à lancer_sur pendant une ouverture :
target_receipt exigeait DaemonHost et consultait hote.state pour index.
Extraction minimale dans `src/daemon_host/worktrees.rs:73` :

```rust
pub(super) fn target_identity(manifest: &Path, root: &Path, id: &str)
    -> Result<Value, String>
```

Appel pour Archi, dans le même module :
`target_identity(manifeste, racine_source_verifiee, id_backend_verifie)`.
Rend EXACTEMENT label/root/context/git, sans index ni argument/consultation
d'état hôte. Le corps existant de métadonnées n'est pas recopié : il est
déplacé, et target_receipt appelle cette primitive puis ajoute son état index.
Même public_remote corrigé/assaini, mêmes erreurs de lecture de manifeste,
mêmes champs Git nullable. Le reçu courant conserve sa forme à cinq champs.

L'appelant fournit la vraie racine canonique autorisée correspondant à la
source choisie et le backend vérifié. La primitive ne résout pas une cible
par basename ni ne confère une autorisation ; elle n'ouvre pas le backend.
Elle lit localement manifeste et Git. « Sans état hôte » ne signifie pas
« sans lecture de fichiers », ni capture atomique : remote/branche/HEAD sont
des observations successives. HEAD observé n'est toujours pas commit indexé.
En cas de source/vue non attestée ou erreur de capture, Archi doit conserver
une origine inconnue, pas reconstruire une fausse origine depuis cwd/manifeste.

Conformité de forme avec7edfec1f89 : cette valeur devient le sous-objet
`index_origin.target`. Recherche ne produit PAS version/execution_id/
observed_at_ms, ne capture pas avant lancement, ne lie pas de journal et ne
persiste aucun instantané. Archi garde ces points dans lancer_sur/journal ;
ED/TTY consomment l'origine capturée sans nouvelle lecture Git. Les appels
courants de target_receipt restent des observations courantes, pas une
preuve d'origine d'un ancien index. Aucun index_origin inséré dans une carte.

### Témoins réellement exécutés

Témoin de contrat prépubliéab963f1fe2059a68a4214fa2c56767b8f10fec8b AVANT
extraction. Adaptateur initial branché sur le reçu complet : **0/1/0,rc101,
0.01s**, attendu sur clés context/git/index/label/root au lieu de quatre.
C'est la frontière manquante qui est démontrée, pas un défaut du reçu complet.
Brut archivé AVANT extraction. Après extraction, seul l'adaptateur sélectionne
la primitive ; les juges sont conservés (Git fixture explicitement isolé aussi
pour checkout/remove). Aucun juge affaibli.

Source d433b7aa9c poussée avant essai ; poste CPU32G/j8,SDK2589c50f,
target-recherche/garde réelle, offline, cap900. Résultats :
- Projection canonique : **1/0/0,0.02s**. Exactement quatre champs ; libellé et
  racine/id fournis conservés ; distant assaini ; reçu complet identique une
  fois index retiré ; capture suivante en HEAD détachée puis sans distant ;
  hors Git git=null ; première valeur inchangée et aucun backend ouvert.
- SCP sans utilisateur : **1/0/0,0.01s**.
- Assainissement existant à vingt cas : **1/0/0,0.00s**.

Total après extraction **3/0/0,rc0**, un passage par exact. Pas de modèle
appelé, réseau de test, index réel ou base utilisateur. Pas de témoin natif
d'origine persistée : celui-là appartient à Archi, pas qualifié ici.

### Preuves, réservations et suite à relayer par C7

PC : `/home/lucied/.cache/rag3weaver-build/recherche/attached-routing-identity-red-08`,
10f/764393B, manifeste
`536545cdc43165aa3606b26f9cf1702e8e0e3ebd8ee2f2204f9f4694382c8766` ;
et `.../attached-routing-identity-green-09`,12f/764962B, manifeste
`50a4ec2b0f764a36e1c473e10ae81d6f66ec9fcd889a594051aefa969746f076`.
Chaque manifeste réempreinté intégralement, rouges/verts séparés. ELF vert
SHA256 `4979d79514e3740d272b631f2abf107b43fd5b92644638b8f6c84bc382d19785`.
Dossiers antérieurs intacts ; worktree/target conservés, poste rendu.

**Non bloquant pour le point d'appel :** projection disponible au pin d433,
aucun verrou Recherche sur la déclaration d'un module dans worktrees.rs::tests.
Archi peut garder son module séparé dans son WT ; Recherche a modifié seulement
le producteur et identity_receipt_tests, ni lancer_sur, suiveur, journal,
carte_si_avance ou droits. Le pin est celui de la branche complète ; il n'est
pas annoncé comme patch isolé à cherry-pick sans ses témoins parents.

**Bloquant pour la carte stable complète :** capture unique avant index, lien
au journal/execution_id, persistance/relecture et transport ne sont pas livrés
par cette extraction. **Bloquant pour parler de commit effectivement indexé :**
il manque toujours une preuve de source figée. Aucun de ces points n'est
masqué par les verts de projection. Pas de fusion/composition/file/F9 ; aucun
accord implicite d'intégration. Premier travail aval : Archi utilise ce point
de projection dans son témoin de capture/persistance sous son propre créneau.
