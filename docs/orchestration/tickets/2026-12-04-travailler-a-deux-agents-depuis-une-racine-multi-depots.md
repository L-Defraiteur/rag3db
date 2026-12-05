# Travailler à deux agents depuis une racine multi-dépôts

- **État** : ouvert
- **Famille** : produit
- **Gravité** : premier usage professionnel bloqué si l’agent ne retrouve pas les index de ses dépôts depuis la racine.
- **Atteignable en service** : oui, TTY lancé dans un dossier parent hors Git.
- **Touche rag3weaver** : oui, projet, routage de recherche, TTY, mémoire et boîte des agents.
- **Pour** : orchestration ; TTY pour le parcours réel, Recherche pour les cibles, mémoire et architecture pour la reprise entre agents.
- **Signalé par** : Lucie le 4 décembre après l’essai sur son projet professionnel.

## Premier résultat utile

Depuis la racine avec le vrai TTY et le profil ChatGPT personnel, inventorier les dépôts autorisés, retrouver ou indexer « server » sur la révision choisie, chercher dans l’index depuis cette même session et ouvrir un passage. Question métier de lecture : suivre une route réelle de la déclaration au traitement et à un test s’il existe. Rendre les références du dépôt et de la révision et les chemins/lignes vérifiables. L’absence de test doit pouvoir être signalée. Ne pas changer le checkout de Lucie. Si la révision release est nécessaire, utiliser une vue ou un worktree distinct, vérifier la référence distante avant de dire « à jour ». Aucun push dans le projet professionnel.

Les 40 enfants Git directs comptés sur la copie PC ne constituent ni un inventaire récursif ni 40 index à reconstruire. Étendre par lots après le premier succès. Inventaire avant action, résultats par cible (déjà cherchable, à créer, en cours, échec), gestion des homonymes, possibilité de reprendre sans doubler une indexation. Mesurer coût disque et mémoire et respecter les services d’embedding et les verrous. Le lot complet n’est terminé qu’après vérification sur tout le périmètre convenu ; un index « prêt » doit rendre une recherche effectivement adressable depuis la racine.

## Identité de projet, membres et mémoire

Réutiliser le projet déclaré dans projects.json, ses dépôts/backends et l’association de tâche existante. Proposition : associer une racine canonique à un projet connu ; la session lancée là peut résoudre ou se voir proposer son handle. Un dépôt peut appartenir à plusieurs projets. En cas d’ambiguïté demander un choix, puis mémoriser le choix de session. Le chemin ne donne aucun droit. Rendre consultables les pairs réellement associés et visibles dans ce projet avec leur disponibilité. Éviter la diffusion à toute la machine et ne pas fusionner les conversations.

Oracle de coopération : deux sessions ordinaires lancées séparément à la racine retrouvent le même projet. A trouve un élément, dépose une fiche sourcée (cible, révision, chemin/lignes), découvre B et lui adresse une question. B reçoit le message, lit la source avec ses propres droits, répond à A. Une session neuve retrouve la fiche après fermeture sans recevoir l’historique du chat. Un autre projet ne reçoit ni présence, ni message, ni fiche sans partage explicite. Prouver séparément présence, livraison de message et persistance. Vérifier ce que la boucle du modèle voit effectivement.

## Conditions du premier essai

Ne pas redémarrer le TTY de la tablette fermé par Lucie. Sur luciepc, distinguer vraie copie professionnelle, fixture et emplacement de l’index. Utiliser le TTY natif, jamais le lanceur chat réduit à save_artifact. Prévol sans génération, outils effectifs, profil personnel seul, hôte jetable hors 7991, capture et trace privées avant modèle. Pas de secrets, de publication de code, de copies du corpus ni de bruts métier dans ce dépôt ; choisir une tâche de lecture et limiter le contexte aux pièces nécessaires. Un refus, une exigence de reconnexion ou une route non exposée est un résultat à diagnostiquer. Pas de promesse de compatibilité tablette à partir d’un succès PC. L’indexation de masse et la pile de mémoire ne sont pas des préalables au premier parcours.

Réutiliser le ticket de routage 2026-12-04-rechercher-un-depot-attache-depuis-le-parent.md sur la branche Recherche et le [ticket de lecture de mémoire](../../memoire/tickets/2026-11-21-l-equipier-ecrit-sa-memoire-mais-ne-la-relit-jamais.md). Pour le catalogue, voir extension/rag3weaver/src/daemon_host/projects.rs et projects_tests.rs. Les succès de branches isolées ne qualifient pas le binaire installé.

## Prévol Recherche après correction du périmètre source — 4 décembre

[Rapport Recherche02](../../recherche/04-12-2026/02-prevol-inventaire-multi-depots.md).
Source opérationnelle tablette uniquement (chemin privé conservé sur PC),
exception RO métadonnées Git ; copie métier PC EXCLUE. Aucun contenu métier,
fetch, branche changée, index ouvert/construit, modèle ou parcours TTY lancé
par Recherche. TTY reste seul porteur du vrai ChatGPT/server et des fetches.

Inventaire par frontières : **267 occurrences directes,18 Git communs**,18
marqueurs.git dossiers/249pointeurs,272chemins worktree dont5horsracine non
inspectés ;15groupes de même distant/HEAD. Zéro gitlink aux HEAD observés,
liens non suivis. Limites explicites : profondeur hors Git5,49branches de
conteneurs bornées, dépôts imbriqués indépendants non exhaustifs. Ancien
compte PC40 et balayage exploratoire tablette63 exclus du total final.

Onze dépôts logiques avec release connue localement, sept sans ; **aucune
fraîcheur attestée**. Avant toute indexation : remote configuré vérifié,
fetch release réussi par TTY, SHA exact conservé, checkout utilisateur
préservé ; réseau/branche absente=>état explicite, aucun HEAD/ancien
origin/release de repli. Dédupliquer au même dépôt/SHA sans fusionner les
occurrences/droits, et ne pas annoncer un commit indexé sur seule observation.

Profil PC par défaut :3inscriptions/0projet déclaré ; aucun index cherchable
ou réutilisable attesté. **Bloquant pour conclure sur le vrai parent :**
profil TTY non relié, registre tablette hors exception et donc non inspecté.
Inaccessible/inconnu ne vaut pas vide. list_worktrees peut relancer un index,
pas utilisé en prévol. Réemploi des témoins deux cibles f11 et producteur
canonique d433, pas de vert transféré au binaire installé.

Source/tablette btrfs205.61Gio libres, données/cache PC btrfs172.77Gio libres
sur UNE réserve commune. Blob sizes HEAD13.925Gio par occurrences,13.182Gio
par paires Gitcommun/HEAD ; ce n'est pas le volume d'index. **Bloquant pour
lot de masse dimensionné :** coûts morceaux/vecteurs/native/temp/quotas non
mesurés. Proposition : TTYserver d'abord, puis lot Recherche de découverte
RO scoppée au projet/profil, puis un dépôt complémentaire après mesure.
Oracle : vrai outil offert, contexte exact, recherche indexed +passage et
lignes à la bonne révision, refus hors droits, réutilisation sans second
lancement. Coopération/mémoire ne sont pas qualifiées par cet inventaire.

Preuves privées PC multi-repository-preflight-10,13f/6935677B, manifeste
`3f8813f3412bbb5ccdb2bdbe4f6832b888270625f259d212f8a5e85c456f4cae`.
Aucun contenu métier/chemin sensible publié, aucun lot déposé. Ticket ouvert.

## Diagnostic RO Recherche unique du refus concurrent Archi19

[Rapport Recherche03](../../recherche/04-12-2026/03-diagnostic-attachement-concurrent-meme-racine.md),
source9862db9571 et rapportcafda75d56 relus sur PC, evidence-7b1f.json/summary
personnellement réempreintés. Même racine canonique, même endpoint et serveur
4threads : **création concurrente de la MÊME cible**, pas deux dépôts homonymes.
TTY resolve→open_folder→POST/session+dossiers/ouvrir→ouvrir_un_dossier→
attach_with(false)→add_files. Test manifeste.exists707 puis refus dossier.exists
code_tree253 non sérialisés ; dossier créé265 avant copie266 et manifeste
final écrit299. Existence du dossier ne vaut pas publication de cible.
Message exact et source établissent la décision périmée ; horodatages internes
et micro-ordre des créateurs non observés, aucun double writer affirmé.

**Bloquant pour le démarrage natif au pin témoin.** b5b19/d433 ne sont pas
ancêtres de9862, leur résolution canonique/verrou n'est pas présente. La
branche Recherche vise déjà cette fenêtre, mais aucun de ses verts ne
qualifie deux clients simultanés. Contrôle discriminant proposé NON JOUÉ :
même racine concurrente avec retenue prépublication=>1inscription/2acceptations/
mêmecontexte ; racines distinctes homonymes=>2identités, sans transfert de
droits. Barrière déterministe à convenir, aucun remove, suffixage artificiel
ou rejeu opportuniste. Archi garde le témoin natif ; base explicite avant
reprise, aucun correctif runtime/union ici.

Projet/pairs/boîte/livraison restent NON ATTEINTS après ce premier refus ;
rc0 du seul client restant ne vaut pas succès métier. Un seul diagnostic,
PC uniquement, aucun accès métier/Sairen, build/test/index/suppression.
Preuves RO multi-root-concurrent-attachment-ro-11,3f/22182B, manifest
`78a905314643e76e30abe2d01949e7343910a74180216bbdb7c25f1f8ed16477`.

## Contrôle comparatif isolé : historique conservé avant Recherche

Historique a35184023d (base9862 sans verrou), un passage0/1/0,0.42s,rc101 :
premier retenu après mkdir/avant manifeste ; second refuse existe-déjà en13ms ;
une inscription/base/indexings0 après libération. Bruts et ELF archivés, cause
diagnostiquée AVANT préparation de la seconde base. Aucun rejeu historique.

Même fichier de témoin et même sonde cfg(test) désormais publiés sur cette
branche Recherche, descendante b5b19ed340. Aucun ajout/changement de verrou
produit : le contrôleur est extérieur, seul premier retenu, second attend
éventuellement le verrou EXISTANT. Une seule passe prévue sur cette base,
mêmes oracle/profil/source racine factice ; aucun index métier ni TTY.
Archi garde ses témoins natifs. Résultat à consigner séparément, sans transférer
le vert de cette primitive au projet/pairs/boîte.

## Contrôle discriminant isolé Recherche : historique puis verrou existant

[Rapport Recherche04](../../recherche/04-12-2026/04-comparaison-attachement-concurrent-sans-index.md).
Témoin prépublié a35184023d sur9862 sans verrou, puis fichier IDENTIQUE
SHA29530bd26d67e6accbed0617433c9aedb651944b0f092a240793779de1fe2658
sur Recherche e85a2b9f3dd43c5a6e4bf18f42d898bd045772b4 (descendant b5).
Sonde cfg(test) aprèsmkdir/avantcopie ; contrôleur extérieur, aucune attente
à deux à l'intérieur du verrou, aucun nouveau verrou de production.

Historique un passage **0/1/0,0.42s,rc101** : dossier présent/manifeste absent,
second refus existe-déjà en13ms avant libération ; après,1inscription/1base/
indexings0. Bruts+ELF conservés, diagnostic poussé724e5f096f AVANT seconde base.
Recherche un passage **1/0/0,2.53s,rc0** : second attend la publication,
2acceptations/mêmeid,label,manifeste,base et racine ;1inscription/1base/indexings0.
Pas de suffixe, suppression d'inscription ou rejeu. Même contrôle sur mêmes
config/hôte/racine à l'intérieur de chaque exercice, pas une comparaison
naïve des ids entre TempDir distincts.

Preuves PC concurrent-attach-comparison-12,30f/1214490583B, manifest
`a3c54820a090fa7292b742c663c0f735123203691ab6f0c231bb1cfe99bd6187`.
**Non bloquant pour ce contrôle :** mécanisme existant qualifié isolément.
**Bloquant pour le parcours complet :** TTY natif/choix projet/pairs/boîte
restent chez Archi ; cross-process distinct non testé, aucune union/F9/file.
Deux WT personnels conservés, target unique revenu côté Recherche9.71Gio,
poste rendu. Aucun accès Sairen ou indexation métier ; aucun modèle réel.

## Base explicite prête pour le futur témoin TTY concurrent — préparation seule

[Rapport Recherche05](../../recherche/04-12-2026/05-base-explicite-temoin-tty-concurrent.md)
et audit JSON joint. Branche personnelle PC codex/recherche-tty-concurrent-base-04dec,
parent75e679cc3c (Rust identique à e85, mécanisme b5 présent). Deux fichiers
cfg(test) seulement portés de9862db9571 : ordinary_sessions.rs exact et sa
déclaration exacte dans projects_tests.rs. Aucun import des17autres chemins
modifiés depuis l'ancêtre commun d5beef, aucun changement produit/assertion.

Filtre exact transmis au relais C7/Archi :
`daemon_host::projects_tests::ordinary_sessions::ordinary_sessions_offer_the_declared_projects_before_implicit_assignment`.
Concurrent original, pas le séquentiel bfdf. **Non bloquant** portage statique
sans conflit identifié ; **bloquant pour qualification** aucun build/run
réalisé, codeparsers non matérialisé (gitlink exact préservé), aucune réussite
native prétendue. Archi garde la passe après son contrôle de choix de projet,
source/binaire TTY concordants et nouvelle preuve privée. Pas de nouveau GO
run, F9 ou file déduit ; branches et preuves antérieures conservées.

Pin SOURCE prêt à relayer par C7 vers Archi :
**a19cb9195624d0ae0d9c2545efc76553ead9f073**, branche
codex/recherche-tty-concurrent-base-04dec, distant vérifié. Témoin9862 exact
SHA256d29544aaf95d510cd2662f9eee65214f33b2e6ee855e0ba137dc2d751de694b0,
7755entrées protégées0écart mode/OID. Ce pin n'est pas qualifié par un build ;
Archi garde la passe après son contrôle de choix de projet. Sources et preuves
anciennes intactes, aucun target créé, aucun index ou message interfil direct.

## Lot ciblé Recherche : pose initiale atelier, 5 décembre

Refus Archi cf30be4473/a19 recoupé : collision cp config/atelier/templates,
en AMONT du verrou d'inscription du dépôt. Deux appelants poser_l_atelier
(CLI atelier et ouvrir_un_dossier) ; pas de verrou autour de cette pose.
Le manifeste de gabarit peut aussi être vu par le raccourci de l'hôte avant
sa configuration. Réutiliser la sérialisation existante si adaptée et publier
la configuration complète, pas préinstaller pour contourner le refus.
Témoin Rust direct prépublié : config/data vierges, deux appels, premier retenu
après copie avant configuration ; capturer visibilité finale et instantané
à CHAQUE retour (types, DB, root, launched_from, templates, livre). Aucun
backend/index/modèle ni Sairen. Rouge attendu à conserver et diagnostiquer
avant correction ; aucun nouveau passage TTY, Archi garde l'original inchangé.

Rouge prépublié45fb113e8e : **0/1/0,0.06s,rc101**. Config/data initialement
absentes, premier retenu après copie : manifeste final déjà visible. Second
retourne OK/reused sur JSON typé valide MAIS database/root/launched_from
incorrects et livre absent. Observation avant assertion ; ELF/bruts archivés
avant correction. Cette publication prématurée déterministe n'est pas le
même stderr cp qu'Archi, mais confirme l'initialisation partagée non atomique.
Un verrou sur poser seul ne protège pas le fast path de l'hôte qui voit le
fichier. Correction prévue : réemployer with_tree_registration, préparer à
l'écart, écrire la provenance pour le chemin final puis publier atomiquement.
Pas de suppression/réparation silencieuse d'installation incomplète existante.

## Archi — union bootstrap/contexte, 5 décembre

7671+patch e4ec exact composés4ad597 sans conflit, description notify_user de7671 conservée. Premier exact témoin inchangé rouge de harnais : noms de sessions absents du texte, corrélation vide alors que les projets sont reçus. Rouge conservé ; correction autonome autorisée : rattachement au manifeste PreparedBackend réel / Tache, présence d’observations exigée. Source6f29b5273d, harnais seul modifié, même contrôle1/0/0,7.25s,V E R T/restes[]. Deux clients/tâches et3observations chacun, deux projets visibles, selected=null sans choix imposé. Choix interactif TTY/présence/livraison restent distincts. Voir [rapport04](../../rag3weaver-archi/05-12-2026/04-union-bootstrap-contexte-deux-tty.md).

## Archi — migration déclarative du contexte, 5 décembre

Source df0c24cf48 sur base compatible05bd. Hôte conserve faits structurés ; politique/formulation déplacées vers context.project de texts.json, et voisins workspace/expected_report/expected_approval sur même mécanisme existant. Plus de prose concurrente Rust dans ces blocs. Témoin4495 prépublié rouge0/1/0 puis identique vert1/0/0,1.10s : surcharge A→B entre deux tours du même hôte sans recompilation, faits/projets conservés et project=None. Refus de recette SHA intermédiaire conservé, avant test et réparé sans produit. TTY coordonné, ses choix effectifs restent distincts ; Step::tool_defs/browser réservés C7 inchangés. Voir [rapport05](../../rag3weaver-archi/05-12-2026/05-politique-projet-dans-les-gabarits.md).

## Archi — geste explicite de choix humain, 5 décembre

Capacité bornée : action de tâche ouverte vers resolve_project/set_task_project existants, pas nouveau modèle métier. POST /ide/teammate/project {backend,task,project}, titre humain réel, reçu canonique, sans demande ni réveil. TTY garde /project ID via post_typed ; phrase libre9f0a reste distincte. Source80615a1f3e, preuve native ciblée finale1/0/0,0.90s : B, refus agent/projet inconnu/tâche absente, prochain tourB puis réouverture/registre inchangé. Risque de contournement vu rouge par ancien mailbox.project puis corrigé : titre humain requis avant toute écriture/lancement là aussi. Gabarit contrôle présentation/consigne ; modèle entités/liens/règle projet encore existant projects.json, pas migration métier multiproduit réalisée. Voir [rapport06](../../rag3weaver-archi/05-12-2026/06-selection-explicite-par-geste-humain.md).

## Correction de cadrage DAG — Archi, 5 décembre

27a0227e01 appliqué en lecture :9f0a produit instruction/text/by human, sans reply_to/ID projet structuré. Premier lien manquant : enveloppe hôte (id/by/reply_to/task) retirée avant facts request/recent du hook at_turn_start, dont le port turn est déjà JSON. Cible proposée = liaison de ces valeurs existantes, PAS nouvelle primitive native présumée. Ask/Listen et réponseTTY corrélée existent ; accessibilité du hook (retour précoce sans mémoire/scout), question box et écriture du modèle déclaré à vérifier ensuite. Route80615 est une option de compatibilité prouvée, pas nécessité native déduite ni parcours DAG livré. Aucune nouvelle suite/runtime. Voir [rapport07](../../rag3weaver-archi/05-12-2026/07-premier-lien-tty-vers-graphe-de-choix.md).

## Archi — obstacle d’invocation du DAG, 5 décembre

Témoin a7d99436c2 après correction de métadonnée du montage8840, sans runtime. Graphe utilisateur chargé/observe.result vérifié et port turnJSON lié statiquement ; vraie ligne humaine id/by reçue, sans reply_to, tour Callback terminé. Natif0/1/0,0.90s : premier invariant manquant=graphe effectivement exécuté. turn_start.rs219–220 retourne None si mémoire absente et scoutoff AVANT chargement/exécution du graphe. Aucun service artificiel activé. Arrêt : données tâche/enveloppe dans DAG et libre/réponse corrélée NON ATTEINTS. Voir [rapport08](../../rag3weaver-archi/05-12-2026/08-hook-de-tour-ferme-sans-services-optionnels.md). Aucun pin fonctionnel de liaison ni sélection projet déduit.

## Archi — DAG déclaré atteint, enveloppe absente, 5 décembre

Source6fa97474d7 sur base5d8ca, témoin a7d994 byte-identique. Déclaration valide de graphe utilisateur réemployée pour invocation sans mémoire/scout ; défaut sans déclaration inchangé, attente max_ms et frontière stop conservées. Une passe0/1/0,0.83s : ancien invariant DAG atteint franchi (trace received et marqueur), un callback local sans service activé. NOUVEAU premier rouge : turn.task.backend Null au lieu du backend réel ; received reste request/recent/recall/scout/threshold, enveloppe hôte non transmise. Arrêt sans raccorder les données ni rejouer. Pas de pin humain complet à prêter à TTY. Voir [rapport09](../../rag3weaver-archi/05-12-2026/09-dag-atteint-enveloppe-absente.md).

## Archi — tâche/ligne/question reçues par le DAG, 5 décembre

Source b8618acf05, port turn JSON existant : task vérifiée, interaction de boîte complète id/by/reply_to conservée, question seulement si retrouvée dans la même boîte. Aucun choix/setter/port nouveau. Témoin étendu avant correction e408 : rouge0/1/0 absence task, puis identique vert1/0/0,0.89s. Premier message libre→free ; vraie question edit_plan puis réponse humaine reply_to→question exacte et sortie correlated. Sans mémoire/scout/fournisseur ; réponses limitées au graphe explicitement déclaré, pas de nouvel appel scout implicite. TTY reçoit le pin/contrat, choix et écriture restent dans sa composition de DAG à qualifier ; critère fluxc7fa séparé inchangé. Voir [rapport10](../../rag3weaver-archi/05-12-2026/10-ligne-humaine-et-question-dans-le-dag.md).


## 5 décembre — suite TTY : identification et association du choix

Base4dae6b6b71, branchecodex/tty-project-choice-association-05dec.
Même question/réponse humaine corrélée/Listen ; ajout Rhai pur pour reconnaître
le projet parmi les2propositions et exposer observation+vraie tâche. Puis lecture
état et registre, sans projet dans requête ni appel setter du juge/du modèle.
Premier manque d’association à isoler avant TTY, client intact ; aucune écriture
sur projets depuis Rhai. Pas /project, Sairen, fournisseur ou service partagé.


## 5 décembre — projet identifié mais association non raccordée

Source9ac95c3bf65f0a0b81ddb8f113b5c59d30798c0f/base4dae, branchecodex/tty-project-choice-association-05dec.
Rapport docs/tty/05-12-2026/06-projet-identifie-association-non-raccordee.md.
UNE passe0/1/0,1.65s : question réelle, réponse humaine corrélée, Listen puis
Rhai pur identifient borealis-fixture et vraie tâche. Project en mémoireNone,
champ absent au registre relu. Assertion d’association rouge, pas de TTY après.
Aucun setter appelé : manque d’arête d’effet/capacité, pas un refus d’écriture
exercée. PropriétaireArchi/intégration hôte, contrat à recouper C7 ; trace n’est
pas commande, Entity/LinkRecord n’est pas Tache.project. Pas d’injection juge,
/project, modèle autorisé à écrire ou client modifié. Preuves/manifest au rapport.

## Archi — frontière de l’effet d’association, 5 décembre

Relecture du rouge9ac/f1f8 sur branche distincte, sans répétition : le contrat existant expose trace, pas une demande d’effet attestée. Ne pas interpréter une sortie Rhai arbitraire comme choix humain. Réemploi possible du setter/resolve_project, boîte de tâche, Registry.launcher_of/end_of et candidates ; manque la liaison déclarée de l’effet à la question/réponse humaine acceptée, avec cible imposée par l’hôte. Course concrète : answer du registre précède append de la ligne humaine, donc Listen fini ne garantit pas encore le reçu persistant. Plus petite brique et refus substitution/cible spécifiés au [rapport13](../../rag3weaver-archi/05-12-2026/13-contrat-effet-association-projet.md), avant extension d’autorité. Aucun runtime/test/PTY lancé ; pas de vert association annoncé, ticket ouvert.

## Archi — confirmation après enregistrement de réponse, 5 décembre

Source350042b472 : capacité interne Registry.answer_after_recording, utilisée au point d’append existant de post_to_teammate. Validation de question/token → append réel de la ligne avec provenance → fin consommable, sous verrou de fermeture existant. Échec de persistance ne publie pas la réponse. Provenance/corrélation restent celles de boîte (id/by/reply_to/handle) et launcher_of du registre ; aucun champ/convention public ni droit d’effet ajouté. Témoin natif HTTP770f/c182 : rouge d’oracleHTTP conservé puis rouge produit0/1/0,3.67s (Permission denied mais fin publiée), identique après fix1/0/0,11.56s/validation-63ns9vab VERT/nettoyé. Humain persisté distinct de défaut même valeur, échec sans fin, autre tâche vide. Voir [rapport14](../../rag3weaver-archi/05-12-2026/14-reponse-enregistree-avant-consommation.md). Association9ac non rejouée, toujours absente ; effet séparé reste à construire, sans pouvoir déduit de trace.


## 5 décembre — reprise client sur effet506f

Branchecodex/tty-project-graph-client-05dec, base506f735d22.
Question fromgraph ignorée par Boite : ciblé rouge db304 puis fix clientf5c1,
même ciblé1/0/0 (corrélation et refus graph approval/proposal conservés).
Reprise autorisée du vrai PTY : graphe effet qualifié, libellés proposés dans
question de gabarit, demande et réponse au clavier seulement, aucune attribution
juge. Vérifier boîte reply_to humaine, tâche/registre et relecture hôte ; premier
nouveau rouge conservé. Pas /project, Sairen ou modèle réel.


## 5 décembre — choix par question corrélée depuis le vrai TTY : qualifié

Source94cbaf03d2f0b911a76c4cb7b23be3224e3e191a/base506f, branchecodex/tty-project-graph-client-05dec.
Rapport docs/tty/05-12-2026/07-choix-correle-depuis-le-tty.md.
Correctif Boite fromgraph/question seulement : rouge db304 puis même ciblé
vertf5c1, négatifs approvals/proposals graph inchangés. PTY riche1/0/0,6.38s :
demande et libellé de réponse au clavier, question réelle, reply_to+byhuman/tty,
effet du graphe enregistreborealis-fixture en tâche/registre ; nouvel hôte relitB,
registre inchangé. Aucun setter juge, /project ou modèle autorisé à écrire.
RougePTY1s conservé ; fenêtre de fixture déclarée5s, rendu mesuré1795ms/réponse1796ms.
Runtime/plafonds ressources inchangés ; client sorti0, gardesnettoyées.
Ce vert est réponse corrélée exacte, pas phrase libre9f0 ni nouvelle session
TTY--continue ou question durable en attente. Autres suites du ticket ouvertes ;
aucun Sairen/SSHréel/fetch/déploiement et aucun enqueue. Preuves/manifest au rapport.

## Archi — présence depuis sessions ordinaires, 5 décembre

Source029b8d6b94 sur compositionTTY94cb/b848 figée. Une passe0/1/0,6.93s/validation-ry0jwbbf ROUGE/restes[]/nettoyé : trois clients réels même racine sortent0, deux tâchesBorealis et contrôleAurora effectivement associés par question/réponse humaine synthétique/effet, sans setter du juge. Catalogue41capturé dans les vrais callbacks : pas d’opération de découverte de pairs, list_worktrees également absent ; aucun appel d’outil absent forcé. Premier invariant manquant=A découvre identitéB ; B→A/exclusionautreprojet/adresse/livraison NON ATTEINTS. Projection hôte agents.rs existe pour vue humaine, pas offerte scoped au modèle. Propriétaire du raccord=hôte/capacités/catalogue Archi à coordonner ED, pas clientTTY. Aucun runtime/protocole parallèle ajouté. Voir [rapport16](../../rag3weaver-archi/05-12-2026/16-presence-non-offerte-aux-sessions-ordinaires.md).

## Archi — découverte scoped des pairs, 5 décembre

Sourcef56651be2a (produitb5c/gabarit corrigé seul), base029b/1a519+TTY94cb figé. ED recoupé : origine step.files, façade avant modèle, mêmes catalogue/dispatch, pas de verrou ; Step::tool_defs/browser préservés. Gabarit list_project_peers compose Rhai→CallTool nommé task_read, projection Tache/agent_key filtrée par hôte sur le projet explicite courant AVANT fourniture au graphe, aucune portée choisie par modèle ni vue globale. Même témoin3sessions : rouge b5c d’entrée Rhai absente conservé, puis1/0/0,7.16s/validation-2v8r_ui8 VERT/nettoyé ; A→B et B→A dans reçus réels, contrôle autreprojet absent. Référence {kind:agent,id:agent:…}, coverage tâches ouvertes connues de cet hôte ; pas adresse ni droit d’envoi. Aucun send_to_session dans catalogue ordinaire, pair non activé, message NON TENTÉ. Voir [rapport17](../../rag3weaver-archi/05-12-2026/17-decouverte-des-pairs-du-projet.md). Pas de client/fournisseur/Sairen/protocole parallèle ; livraison et portée enfant restent distinctes, ticket ouvert.

## Archi — livraison refusée avant entrée en boîte, 5 décembre

Source9889c35f2e/basef566, test-only ; une passe0/1/0,7.14s/validation-5t9y5ag_ ROUGE/restes[]/nettoyé. A utilise la référence réellement reçue de list_project_peers ; arguments du ToolCall relus et résolution RO vers une seule TacheB du projet, aucune destination injectée. Appel natif send_to_session : okfalse « this task is not paired (teammate.pair) », outil non offert au catalogue ordinaire ; garde avant transport/résolution Pair. Ni entréeB ni consommation, retour NON ATTEINT ; contrôletiers horsdécouverte/aucuneentrée observée, pas de vert isolation d’envoi nominal. Petite liaison manquante : capacité d’envoi explicitement autorisée/offerte depuis tâche vérifiée, résolution unique référence→occurrence/boîte et réemploi post_to_teammate/provenance existants, pas modepair implicite ni bus nouveau. Voir [rapport18](../../rag3weaver-archi/05-12-2026/18-livraison-refusee-sans-capacite-ordinaire.md). Aucun produit/catalogue/client/droit modifié ; arrêt au premier refus, zéro fournisseur.

## Archi — échange volontaire déclaré, 5 décembre

Source45672ba9c1 (produitb660, dernierdelta=témoin), base5c71/9889. Déclaration de fixture racine/projet/deuxparticipants avant démarrage ; défaut sans déclaration inchangé, aucun Pair activé. Graphe send_project_message, caller hôte relit les2autorisations et destination unique à l’envoi, réemploi post_to_teammate/message/réveil et byagent, pas de protocole parallèle ni droit tiré de présence. Un témoin final1/0/0,7.13s/validation-emgr273a VERT/nettoyé : référence réellement découverte→une entréeB→lecture dans son tour→un retour réellement reçuA, également vu dans son tour ; tiers sansoutil/message. Première passe verte avec doubleB émettant2appelsretour distincts conservée ; seul montage borné à un retour puis unicité vérifiée, pas d’idempotence runtime inférée. ED RO sansdéfautconcret, révocation/ambiguïté/concurrence nonqualifiées. Voir [rapport19](../../rag3weaver-archi/05-12-2026/19-contrat-local-echange-volontaire.md). Refus9889 préservé ; pas de droits utilisateurs déployés modifiés, ni client/fournisseur/Sairen/file/déploiement.

### Composition mémoire du5décembre (en préparation)

Mémoire reprend45672ba9c1/7c1aac3b37 et033686b424 dans un WT séparé,
branche cx-memoire-message-compose-05dec-r1. Tâches synthétiques explicites,
message sans réponse puis lecture mémoire B et nouvelle tâche D, contrôle C
sans import. Aucun droit déduit de la présence, aucun rejeu TTY isolé.
Suivi : ticket mémoire2026-11-21-l-equipier-ecrit-sa-memoire-mais-ne-la-relit-jamais.md.

Composition mémoire6980627760 :1/0/0 en3.93s sur tâches explicitement
associées, message A→B sans réponse puis get_fiche/select_sources par B ;
tâche fraîche D sans historique lit, C sans import refusé. Présence/droits
restent séparés ; pas de TTY isolé rejoué ni ACL projet inféré. Rapport mémoire
05-12-2026/01-message-puis-memoire-sourcee.md, limites carry-over/Rust et
nouvelle tâche vs redémarrage TTY explicites. Aucune intégration déduite.


## 5 décembre — raccord TTY ordinaire vers mémoire sourcée, avant jeu

Basefc6abb7bb9/6980627760, branchecodex/tty-project-memory-05dec.
Témoin unique dans chat/tests/tty_project_memory.rs : préparation A via vrais
put_fiche/source, helper banc_avec et4imports qualifiés réemployés ; aucun projet
préassigné. Nouvelle D du TTY dans racine synthétique, choix par question/corrélation
et effet graphe, puis vrais get_fiche/select_sources. Juge sans attribution/histoireA,
projet n’accordant aucun import. Mémoire coordonnée, aucun runtime partagé.


## 5 décembre — raccord TTY/projet vers lecture mémoire autorisée qualifié

Source13d9aafbe6f789b7a00356dce917b064e2f687cd/basefc6abb7bb9,
branchecodex/tty-project-memory-05dec ; rapport docs/tty/05-12-2026/08-tty-projet-et-memoire-sourcee.md.
UNE passe1/0/0,7.98s : A prépare par imports réels, nouvelle tâche D depuisTTY
sans projet préassigné, choix humain corrélé→graphe→Borealis en tâche/registre,
puis vrais get_fiche/select_sources rendent fiche+Source avec révisionGit réelle.
ClésA/Ddistinctes, premiercontexteD sans réponse/consigneA, aucune histoireAinjectée.
Imports4 explicites hérités du manifeste autorisé, pas accordés par projet/présence ;
pas ACLprojet ou lectureseule prétendue. Client/runtime inchangés, isolés non rejoués,
carry-over fallback Rust du banc conservé NONqualifié. Preuves/manifest au rapport,
serveur fermé et gardeVERT/restes[]nettoyétrue. Pas de Sairen/fournisseur/déploiement.
