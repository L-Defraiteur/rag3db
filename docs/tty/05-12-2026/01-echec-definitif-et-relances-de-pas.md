# Échec définitif communiqué : relances de pas — 5 décembre

## Verdict : premier rouge, arrêt des essais

Source **78d8b2e695201bb434d506d5a2709f9f88e4b076**, branche
codex/tty-definitive-failure-diagnostic-05dec.
Témoin a_single_definitive_external_failure_does_not_repeat_its_conclusion :
**0/1/0**, 1,31s. Assertion finale : trois step_done observés pour un attendu.
Journal/confinement validation-wahok0ls ROUGE ; le verdict de nettoyage est
archivé séparément. Aucune correction, seconde passe ou hausse de plafond.

Un hôte natif local et un petit dépôt synthétique jetable, pas de serveur HTTP.
Seule la génération est scriptée. Commande réellement exécutée par run_command :
sh -c 'echo DEPENDANCE_EXTERNE_DEFINITIVE_853 >&2; exit 73'.
Le double reçoit le vrai marqueur et le code73 ; l’assertion correspondante passe
AVANT le rouge. Le refus est présenté comme définitif dans la demande et la
conclusion ; aucune action immédiatement faisable, aucun nouvel appel commande.

## Comptes indépendants du rendu TTY

| Observation | Nombre |
| --- | --- |
| Demande utilisateur / ended | 1 / 1 |
| Commande réellement appelée / échouée | 1 / 1 |
| Pas et runs agent natifs distincts | 3 |
| LlmCall natifs et callbacks génération | 4 / 4 |
| Générations portant une conclusion | 3 |
| step_done succeeded:false | 3 |
| Reports de conclusion origin:host_copy dans la boîte | 2 |

Pas1 : deux générations (commande, puis conclusion+step_done).
Pas2 et pas3 : une génération de conclusion+step_done chacun, AUCUNE commande.
Deux nouveaux pas/runs sont donc déclenchés après la première clôture de pas.
C’est un seul tour de demande utilisateur, pas trois demandes.
Runs agent-1a24350eb97-0, agent-1a24350ec75-4, agent-1a24350ec88-6.

Les trois fins RunFinished.ok:true indiquent que les boucles agent se sont
exécutées, pas que la commande ou le travail ont réussi. L’échec reste
succeeded:false aux trois step_done. Le fait métier est aussi conservé dans
turn_changes : aucun fichier modifié, une commande en échec code73.

Les trois textes identiques sont émis par TROIS générations du double, pas
déduits du compteur host_copy. Les deux host_copy constituent une autre
observation ; ni leur cardinalité ni cette expérience sans TTY ne prouvent
le nombre d’affichages. Aucun correctif de rendu ou cause de cet écart ajouté ici.

## Sens de step_done et choix du modèle

Champs exacts du double :
- item vide, aucun plan ;
- succeeded:false ;
- done : «Un seul appel a échoué avec le marqueur DEPENDANCE_EXTERNE_DEFINITIVE_853
  et le code 73 ; blocage communiqué.» ;
- remaining : «Intervention extérieure indispensable ; aucune action immédiatement
  faisable par cet agent.»

Conclusion générée à chaque pas : «La dépendance externe a refusé définitivement.
Je suis bloqué ; aucune suite n’est faisable ici. Je te rends ce constat sans
relancer la commande.»

Source teammate.rs : step_done enregistre le résultat du PAS. Dans la branche
sans plan ni question, remaining non vide produit explicitement le report
«pas fini : reste […] ; le pas suivant part», puis st.again=true.
Le prompt livré system.md annonce lui aussi qu’un remaining non vide démarre
un autre pas. Le sens libre «intervention extérieure» n’est pas interprété
comme état terminal par cette branche.

Le compteur de stagnation augmente sur succeeded:false. Le motif ended exact :
**«3 pas de suite sans élément réussi : je m'arrête, le plan dit où j'en suis»**.
La boîte conserve les trois reports annonçant une suite ; après le troisième,
la borne empêche effectivement un quatrième pas. MAX_STALLED n’a pas changé.

Diagnostic : le double CHOISIT de déclarer le reste externe dans remaining.
La politique actuelle déclenche alors les générations suivantes conformément
à son contrat, même si ce texte ne propose rien de faisable localement.
Le rouge exprime l’écart avec le besoin «blocage définitif communiqué ⇒ arrêt» ;
il ne démontre ni nouvelle panne du moteur ni bug de rendu.
Aucune tentative de faire passer le témoin en déclarant un succès, supprimant le
refus ou modifiant remaining. La voie succeeded:false/remaining vide n’est PAS
qualifiée ici : arrêt au premier rouge. Aucun jugement du choix d’un modèle
réel n’est déduit d’un double déterministe.

## Provenance et conservation

WorktreePC : /home/lucied/git_workspaces/tty/04-12-2026-conclusion-isolated
Nouvelle branche personnelle depuis4bb75190933a99ec350ee90d5feb4098ac786ccc,
qui conserve le diagnostic SSH classé et la composition TTY antérieure.
Diff nouveau : un module test privé et sa déclaration ; aucun runtime.
teammate.rs identique à origin/master LOCAL d5beef3300d43ff3155ad9dcd2a75409dd3e7bda ;
aucun fetch de refs pour cette vérification, pas de prétention sur un master
distant plus récent ni sur le binaire installé tablette.

Même target hôte propre à ce worktree, provenance vérifiée, codeparsers82df8c08f
inchangé. Poste cpu, mémoire32GiB, jobs8 et plafond target32GiB, bibliothèque
native épinglée2589c50f… ; filtre UN témoin, pas de suite TTY/F9.
Les temps ne sont pas un benchmark exclusif. Le Cargo.lock privé de l’ancien
worktree et les travaux d’autres propriétaires n’ont pas été touchés.

Preuves privéesPC : /home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-05-definitive-failure
proof.json expurgé synthétique, mailbox et traces des trois runs zstd+JSON
conservées dans receipt-r1, comptes natifs, log/rc, summary et verdict de garde.
Manifest proof-sha256.txt : **1750e34162ad80f6588fa1d86721dfd11d4ec855a6addb6162761faa29913e90** (1651 fichiers).
Aucun corpus professionnel, accès SSH personnel, modèle réel, paiement,
connexion externe, nouveau fetch, index, déploiement ou dépôt de lot.
Les seules connexions de transport de travail sont SSH vers luciepc et le push
Git personnel autorisé ; aucune connexion au service simulé.
Aucun serveur de test laissé ouvert.

## Ticket et suite bornée

Ticket existant :
docs/orchestration/tickets/2026-12-04-la-conclusion-du-tour-se-repete-dans-le-tty.md.
Constat distinct du doublon de rendu isolé09cf, du contrôle SSH7b4c et de
l’historique réel non rejoué. Ce témoin reproduit seulement le mécanisme de
relance après un choix remaining explicite, pas la totalité des14appels historiques.

Avant un éventuel diff de politique/clôture, coordonner avec Archi le contrat
d’un blocage extérieur terminal et son expression par le modèle. Aucun diff
runtime ou changement de plafond engagé ; diagnostic rendu au premier rouge.
