# Un équipier de code délégué perd les outils accessibles de sa tâche

- **État** : corrigé — d81e1f10aa6226a7dc5efdf0be03823046301a62, PR1239 (3 décembre 2026)
- **Famille** : produit
- **Gravité** : un enfant généraliste ne peut pas lire, chercher ou modifier dans le workspace autorisé sans répéter la liste dans son graphe.
- **Atteignable en service** : oui, AgentTurnNode déléguant à teammate et aux rôles de son adaptateur.
- **Touche rag3weaver** : oui, agent_adapters, contrat AgentTurnNode et son admission/dry_run.
- **Pour** : everything-declarative, coordination Archi et TTY
- **Signalé par** : Lucie, mandat explicite du 3 décembre ; refus document_range observé par TTY dans la concession à deux agents.

## Contrat et frontière

Un équipier de code généraliste délégué reçoit sans liste répétée les outils
réellement accessibles dans le workspace/backend autorisé de sa tâche.
Liste omise : défaut du catalogue autorisé ; liste vide explicite : aucun
outil ; rôle spécialisé : borne supplémentaire ; liste explicite : intersection.
Même contrat pour catalogue affiché, appels exécutables et dry_run, y compris
rôles et port tools. Un appel hors catalogue reste refusé.

Réutiliser catalogue et gardes existants, sans élargir permissions, racines,
sources de données ou politiques d'écriture. Pas de deuxième implémentation
du routage enfant : Archi porte le raccord live/parent/backend en cours.

## Reprise et coordination avant diff

WT propre neuf cx-ed-delegated-tools-r1, base master fraîche b598e3a3e2.
Coordination immédiate demandée à Archi sur agent_adapters.rs/base live et à
TTY sur son rouge document_range (ticket concession à deux agents).
Aucune édition de leurs branches. L1/Usage et le lecteur Design restent
indépendants et figés. Le pin compatible Archi sera consigné avant code.

## Preuve attendue

Témoin rouge publié avant correctif par le point d'entrée AgentTurnNode,
vrais appels lecture/recherche/édition autorisée dans un workspace jetable,
modèle synthétique sans appel payant. Contrôles omission/vide/rôle/intersection,
port tools, catalogue de la requête modèle, appel hors catalogue refusé,
dry_run et isolation workspace/backend. Vert sur la tête corrective exacte,
suites requises et features avant dépôt ordinaire, suivi du verdict officiel.
Ni statut finished ni trace ok seuls ne qualifient les opérations.


Arbitrage de base avant diff produit : Archi confirme source live1db figée,
mais non déposée et dépendante de son arbitrage ancre/carte. Pour ne pas
contourner ces lots, reprise r2 sur master frais seul ; r1/69c3 reste une
préparation historique non qualifiée/non déposée. Propriété politique des
outils agent_adapters/AgentTurnNode ED, aucune édition concurrente Archi.
Futur raccord live préservé par coordination du delta, pas importé artificiellement.
Le refus document_range EXPLICITE sur backend créé est distinct et reste
au ticket concession TTY436746f84e/Archi ; aucun rebinding enfant ajouté ici.


Premier lancement cfa6e7c630 refusé à la compilation du témoin : helper
agent_turn_tests sous cfg openai-llm et import super inutile. Rouge de harnais,
non qualifiant pour le défaut ; log red/tests.log conservé avant correction.
Extraction locale de la vraie réponse, sans changer runtime ni features pour
masquer cette dépendance. Témoins additionnels rôles/ports/dry_run publiés
avant leur exécution et avant tout correctif produit.


8cec70f6e2 compile puis refuse les 11 fixtures avant leur scénario : manifeste
commands=off gardait un outil run_commands (contrat de chargement invalide),
et trois arêtes employaient une syntaxe pointée au lieu du label Mermaid.
Rouge de préparation conservé red2 ; correction fixture seule : retire les
outils à politique run_commands avec la porte off, câble value:tools selon
la syntaxe du système. Aucun correctif runtime encore appliqué.


Rouge produit réel de001f58e5 : 5PASS/6FAIL/0ignored en6,73s sousposte,
red3/tests.log ; omission sans catalogue, vide rôle contourné, nom absent du
catalogue exécuté, rôle lecture dry_run non reconnu et tools câblé qui édite
sous dry_run sont observés. Produit inchangé avant ce rouge. Correctif :
Option tools (omission/vide distincts), intersection commune sur les defs de
OutilsDuChat/DeclarationTools existants, mêmes gardes de tâche et empreintes ;
dry_plan tient compte des capacités de l'adaptateur réel et du port tools
câblé (effet conservateur). Aucun routage backend créé ni classement erreur
Offered modifié : propriété Archi distincte, coordination maintenue.


9314522773 : 10PASS/1FAIL/0ignored en12,14s. Dernière assertion exigeait le
principal intact alors que la fixture avait gardé teammate.workspace par
défaut (sur place). Ce n'est pas une fuite de racine : contrat de fixture
incorrect. Déclare workspace=copy comme le témoin chat_qui_code existant et
ajoute assert_ne des racines canoniques avant toute opération. Gardes et
assertion principal inchangé restent exigées. Résultat historique conservé
(green/tests.log), aucune modification supplémentaire du runtime.


d1525f15de : 11PASS/0FAIL/0ignored en11,96s, mêmes juges, vraie copie
séparée, lecture/grep/édition réels et principal intact. Qualification finale
prévue : ces 11 exacts, régressions AgentTurnNode/B1 et nature dry_run,
check_features9/9 sur tête propre finale. required_suites.sh ne prescrit
aucune suite supplémentaire pour ces chemins. Pas de lib entière auteur.
Target ED connu conservé ; ménage local par helper commun si plafond/volume
l'impose, aucun SDK rebâti. Dépôt indépendant sur master, pas parent live,
ni Usage/L1, ni correction du routage document_range.


Contre-exemple complémentaire avant finalisation : un backend peut donner
le nom read_file à un graphe d'édition autorisé. La table reading_tools ne
suffit pas à qualifier ce catalogue réel pour dry_run. Nouveau juge publié
avant correction : rôle borné read_file, même nom sur graphe/politique write,
dry_run doit remplacer le tour avant le modèle et laisser le fichier intact.
Réutiliser reads_only/snapshot_safe et la politique réelles du catalogue,
aucun routage supplémentaire. La passe 2080 est conservée comme étape,
pas qualification de la future tête comportant ce nouveau juge.


Contre-exemple73b67590c9 : 0PASS/1FAIL/0ignored en2,15s, le dry-run
jouait réellement l'outil d'écriture nommé read_file (red-alias2). Le premier
lanceur exact avait placé --exact du mauvais côté de -- : erreur de CLI
conservée red-alias, non qualifiante. Correction après rouge : factorise le
garde commun reads_only (politique/harnais/hooks) et exige snapshot_safe du
graphe réel pour tous arguments avant la classification Model. Noms seuls
insuffisants, imports non prouvés conservateurs. Omission sérialisée omise,
liste vide sérialisée [] ; aucun changement de protocole public des graphes.
Qualification finale nouvelle tête : 12 juges +5 régressions AgentTurnNode/B1
+1 nature dry_run, features9 ; les verts2080 restent historiques seulement.


Dépôt459a refusé à11:16:39 AVANT mise en file : garde des messages,
commit cfa6e7c630 nommait une session. Code/tests non refusés par ce contrôle.
Ancienne branche et119preuves conservées (rapport661c99590c). Nouvelle r3
sur master frais, même produit mode/OID que459a, historique condensé sans
nom de session, provenance et rouges conservés dans le présent ticket.
Requalification sur nouveau SHA et nouvel ID de dépôt, pas force-push,
pas modification manuelle de file ni redépôt d'une tête identique.


### Verdicts officiels du premier dépôt et reprise du README

11:52:29 : train13ef0690ef surb60d1dc733, navigateur115/2/0. Deux
signatures séparées, pas de causalité ED/CP présumée :

- Fin d'index `la_fin_de_l_index_se_dit_dans_le_chat_de_l_atelier_et_la_barre`,
  navigateur.log:502-503 : PRETE attend #send actif ET #lien flux ouvert
  pendant20s AVANT le scénario d'index ; vue Prêt, pagecomplete,envol[]/erreurs[].
- Attachement `un_worktree_attache_parait_sous_depots_sans_recharger_la_page`,
  log:517-518 : même conjonction PRETE20s AVANT l'attachement ; pagecomplete,
  vuePrêt,enVol[]/erreurs[]. Pas de défaut d'index ou de rattachement établi
  par ce refus de précondition.

11:53:42 : verdict officiel instable, isolés verts×3. Les3bruts relance
survivants sont ceux de l'attachement (1/0/0,1.92/1.90/1.96s) : pas de
bruts indépendants fin_index reconstitués, limite outillage déjà ticketée.
Renvoi diagnostic commun : docs/codeparsers/tickets/2026-12-03-deux-refus-navigateur-du-train-poignees-et-backend.md,
pin b40606ce98 ; signatures distinctes de l'ancre et de la carte d'accord.

11:53:54 : après nouvelle prise avec search-in-files-2, lot ED rendu pour
conflitREADME sur10ef90e2bb. Ce rendu documentaire est distinct du groupe
navigateur rouge et des isolés verts ; aucun rouge de code ED déduit.
ArchivePC journaux-ed/delegated-tools-20261203-return-115354,23fichiers,
manifeste ddd541eabc2e58b2e7d8e2e3b12ed5254fe938be392630f2fd575da8a82f1f7f.

Reprise propre depuis master10ef : sectionED placée avant search_in_files,
entrée nouveautés déplacée hors insertionCP ; aucun code CP importé.
Contrôle de fusion statique avec acf153ab11 exigé : les deux apports README
et nouveautés doivent rester présents, pas seulement disparition des marqueurs.
L'historique final sera condensé sur branche neuve pour ne pas rejouer le
commit README conflictuel avant sa résolution. Qualification exacte12+5+1
et features9 avant nouveau dépôt ordinaire, aucune union routageRO importée.


## Clôture après intégration vérifiée

Le pousseur a intégré le lot ed-delegated-code-tools-2, source
839cd28d9578aba8d476f441d21ef5aab3ca031c, en
**d81e1f10aa6226a7dc5efdf0be03823046301a62**, [PR1239](https://github.com/L-Defraiteur/rag3db/pull/1239).
Contrôle ED direct le3décembre : landed.tsv donne cette correspondance
source→intégré ; log.tsv annonce poussé à12:28:40 ; origin/master est ce
commit au fetch et merge-base --is-ancestor confirme son ascendance.
Ce sont les preuves d'intégration, distinctes des verts auteur.

Qualification de la source déposée :12/0/0 juges produit,5/0/0 régressions
AgentTurnNode/B1,1/0/0 nature dry_run, check_features9/9/tête propre.
Rouges avant correctifs conservés, ainsi que le groupe navigateur115/2/0,
les isolés officiels verts×3 (bruts survivants limités) et le rendu README.
La clôture concerne uniquement le contrat omission/vide/rôle/intersection,
catalogue/exécution et dry_run ; elle n'attribue pas les PRETE au lot et ne
ferme pas leur ticket commun, ni le routage enfant/concession/Rhai.

Pin intégré transmis au Banc et à l'architecture pour leur composition de
lecture masterd81+façade391 ; Banc seul porte cette composition et ses
fixtures. Aucun résultat de cette future union déduit. Pas d'import de
9605/routage ni des filtres d'acteurs/dates. Usage reste rendu, L1 en attente.
Aucun nouveau runtime ni service lancé pour cette clôture documentaire.
