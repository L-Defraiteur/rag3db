# Message puis mémoire sourcée — composition ciblée du5décembre

## Verdict

Source698062776033ebceeb2c0ac0f5f827e2df6fb908 :1passé/0échec/0ignoré,
3.93s ;3574autres tests filtrés NON JOUÉS. Inventaire exact1test préalable.
Portéevalidation-wctmtbus VERT/code0/restes[]/nettoye=true. Aucun rejeu des
lots isolés, F9 ou TTY. Ce témoin reprend le contrat d'échange45672ba9c1
et le raccord imports qualifié033686b424 ; base7c1aac3b37496d9242e7e488aabce9ac14d14fe2
(rapportArchi19). La source033 ne changeait que le témoin et son suivi :
on réemploie les primitives, sans rejouer ni importer son ancien juge isolé.

## Parcours réellement exercé

Petit dépôt Git jetable, route.txt commité. La fiche et sa Source désignent
cible synthetic-repo, vraie révision Git de ce dépôt, chemin et ligne1.
Le modèle est CallbackLlm/MockLlm uniquement. Le texte de la fiche vient du
scénario synthétique ; pas d'exploration de code par modèle réel qualifiée.
A et B sont des tâches réelles explicitement associées au projet shared,
même racine. Le harnais déclare avant démarrage leur participation à
<config>/teammate/task_exchanges.json selon le contrat d'Archi. Aucun
participant ou droit livré dans la configuration d'utilisateurs déployés.

A reçoit une consigne initiale, écrit put_fiche/put_source par ses imports,
appelle list_project_peers puis send_project_message vers la référence
retournée. Le juge ne dépose pas le message de A. La mailbox de B contient
une vraie ligne message signée par agent:memory-a-88bb86 :
« La fiche memoire-note-fixture est disponible ; verifie sa source. »
Cette phrase ne contient pas la réponse. Le tour de B la reçoit, puis appelle
get_fiche et select_sources. Les deux résultats réels contiennent la réponse
synthétique et la révision Git attendue. La clé B est agent:memory-b-d48096,
distincte de A. Les catalogues et tours complets du modèle sont conservés.

D est une tâche fraîche ouverte ensuite, autorisée par les imports déclarés
et associée à shared ; elle ne reçoit ni chat A/B ni réponse dans sa consigne.
Son premier contexte ne contient pas la réponse. Ses get_fiche/select_sources
la retrouvent avec sa propre clé agent:memory-d-4c4c03. Ce point prouve une
nouvelle tâche/session d'hôte sans historique, PAS un redémarrage de processus
TTY ni une récupération après crash. La réouverture d'hôte reste la preuve
isolée du4décembre, non rejouée ici.

C, autre projet et manifeste sans import, tente get_fiche avec le nom connu.
Son catalogue n'offre pas ce lecteur et le résultat réel est unexposed tool
get_fiche sans contenu fiche. Ce refus est une frontière de boîte d'outils ;
pas une ACL par projet. A/B/D ont quatre imports explicites, y compris les
écritures ; aucune prétention de B lecture seule. La présence ne confère
aucun droit mémoire. Aucun nouveau backend mémoire, transport ou ACL créé.

## Limites et refus conservés

Fixture de tâches explicitement associées, pas deux démarrages TTY ordinaires :
ces derniers restent les acquis d'Archi et ne sont pas rejoués. Aucune mémoire
personnelle, Sairen, donnée professionnelle, fournisseur réel ou service partagé.
Plein texte seul et vecteurs en dette annoncés, pas de qualification dense.
Aucun consentement interactif, révocation concurrente ou transport multi-machine
qualifié. La provenance est un chemin source dans la fiche avec Source relue,
pas une relation Fiche→Apport→Source prouvée.

Le montage banc_avec ne copie pas nodes/previous_step : la mailbox conserve
un avertissement et un repli Rust du carry-over. Ce repli n'a pas fourni la
réponse à B/D (contrôles des contextes initiaux) ; le crochet déclaratif n'est
PAS qualifié. Porteur du montage incomplet : mémoire, si une future recette
doit qualifier carry-over ; ne pas prêter un succès produit à ce fallback.
Le ticket mémoire reste ouvert sur rappel automatique et ce périmètre distinct.

Première admissionc9c836 : compilation/inventaire, jeu interrompu AVANT
Running unittests après découverte du scout small blocking par défaut.
Surcharge privée scout off ajoutée avant tout jeu ; pas de fournisseur appelé.
Portéetw7o8ak9 ROUGE143/descendants stoppés/restes[]/nettoye=true, conservée.
Tentativeb58669 :0/1/0 en0.01s avant toute tâche, dossier mémoire privé absent
avant manifeste_jouable ; cause de harnais corrigée et poussée avant jeu.
Portéevf1oha7_ ROUGE101/restes[]/nettoye=true, conservée. Aucun de ces refus
n'est un rouge causal du produit ni un vert réaffecté. Aucun essai après le vert.

## Reprendre / preuves PC

WT : /home/lucied/git_workspaces/memoire/05-12-2026-message-memoire-compose.
Branche : cx-memoire-message-compose-05dec-r1 ; source test698062776033ebceeb2c0ac0f5f827e2df6fb908.
Nouveau fichier uniquement sous chat/tests/project_memory_exchange.rs et
son raccord mod ; aucun fichier de projets/présence d'Archi modifié.
Recette : garde target commune, lib existante du magasin2589c50f,
features daemon,code,rag3db-native sans défaut, locked/offline/j8 ; confineur
commun/CPU/Max32G/high0/CPU400%, délai1200. Aucun nouveau target, build C++,
installation ou déploiement. Targets/worktrees conservés, aucune copie tablette.

Preuves : /home/lucied/.cache/rag3weaver-build/cx-memoire-message-compose-05dec-r1/.
24pièces : scénarios, sources, inventaires, journaux, observations, reçus des
trois portées et hashELF ; manifeste SHA256SUMS :
0e23a5a7920f1d12f79dacef377f71999d3a999831b17df4c5e441834e66e7c5.
Le sous-dossier montage-corrige contient le verdict du test et evidence.json,
13observations modèle ; evidence-summary.json est une relecture hors ligne.
Aucun job/verrou de qualification actif après le retour de la portée.
Pas de dépôt pousseur/master/retrait déduit. Suite utile : raccorder ce
contrat à la résolution de racine/TTY avec Archi, sans relancer ces isolés ;
le rappel privé automatique et l'autorisation mémoire restent des contrats
séparés. Références : ticket mémoire21novembre et ticket multi-dépôts4décembre.

## Arrêt du5décembre — reprise Claude à11h

Ordre d'arrêt de Lucie reçu après les transmissions TTY ; aucun nouveau test,
travail produit, relance ni dépôt en file. Depuis la passation du4décembre :
diagnostic des imports puis qualification native1/0/0 (033686b424, rapport
04-12-2026/03-memoire-partagee-par-imports-fixture.md), enfin composition
message→mémoire6980627760, verdict et limites ci-dessus. Les premiers refus
de recette/harnais et le STOP d'admission restent conservés ; aucun rouge
historique M1 n'est effacé ou requalifié. M1 produit7c36 demeure gelé dans
son autre WT ; aucune décision d'intégration ou de redépôt déduite ici.

Dernier jalon reçu de TTY, NON REJOUÉ ni réaudité par mémoire : source
13d9aafbe6f789b7a00356dce917b064e2f687cd, docs0fb989c2a4, branche
codex/tty-project-memory-05dec, rapport
`docs/tty/05-12-2026/08-tty-projet-et-memoire-sourcee.md` selon la transmission.
TTY annonce1/0/0 en7.98s, portéej66czlrt VERT/restes[]/nettoyée, tâche D
neuve depuis TTY ordinaire, projet choisi au clavier, puis fiche/source
avec ses imports. A/D distincts, pas de réponse/historique A dans premier D.
Client/runtime inchangés ; imports incluent écriture, pas d'ACL par projet.
Fallback Previous step conservé et non qualifié. Preuves annoncées par TTY :
/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-05-project-memory.
Ce résultat du propriétaire ne vaut pas une seconde qualification mémoire.

Première suite utile après reprise : relire ce rapport TTY et ses preuves,
les deux tickets (mémoire21novembre et orchestration multi-dépôts4décembre),
puis décider avec orchestration de la suite/intégration sans rejouer les isolés.
Le rappel privé automatique, la politique d'autorisation mémoire et le
carry-over déclaratif restent distincts et non clos par ces fixtures.

WT PC et branche de reprise :
/home/lucied/git_workspaces/memoire/05-12-2026-message-memoire-compose,
cx-memoire-message-compose-05dec-r1. Source qualifiée6980627760 ; rapport
précédentfc6abb7bb9 ; tête de sauvegarde avec cette section fournie dans le fil.
Preuves mémoire PC et manifeste inchangés : chemins ci-dessus. Aucun nouveau
transfert ou copie tablette. Worktree propre avant ajout de cette section,
aucun WIP privé connu ; aucun équipier lancé par cette session. Les commandes
mémoire ciblées sont terminées, aucune commande de qualification trouvée par
le contrôle ps ciblé, aucun verrou détenu connu. Aucun worktree/target ou
fichier personnel supprimé. Pause active après sauvegarde et vérification
du SHA distant ; aucun travail supplémentaire autorisé par cette passation.
