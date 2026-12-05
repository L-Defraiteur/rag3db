# Travailler à deux agents depuis une racine multi-dépôts

- **État** : ouvert
- **Famille** : produit
- **Gravité** : premier usage professionnel bloqué si l’agent ne retrouve pas les index de ses dépôts depuis la racine.
- **Atteignable en service** : oui, TTY lancé dans un dossier parent hors Git.
- **Touche rag3weaver** : oui, projet, routage de recherche, TTY, mémoire et boîte des agents.
- **Pour** : orchestration ; TTY pour le parcours réel, Recherche pour les cibles, mémoire et architecture pour la reprise entre agents.
- **Signalé par** : Lucie le 4 décembre après l’essai sur son projet professionnel.

## Premier résultat utile

Depuis la racine du projet sur la tablette de Lucie avec le vrai TTY et le profil ChatGPT personnel, inventorier les dépôts autorisés, retrouver ou indexer « server » sur la révision choisie, chercher dans l’index depuis cette même session et ouvrir un passage. Question métier de lecture : suivre une route réelle de la déclaration au traitement et à un test s’il existe. Rendre les références du dépôt et de la révision et les chemins/lignes vérifiables. L’absence de test doit pouvoir être signalée. Ne pas changer le checkout de Lucie. Pour chaque dépôt et à chaque demande, récupérer release auprès du remote configuré. Figer son SHA avant la décision de réutiliser ou construire, au moyen d’une vue ou d’un worktree isolé. Si la récupération échoue ou que release est absente, ne pas indexer HEAD ou une référence en cache. Aucun push dans le projet professionnel.

Le comptage de 40 enfants Git directs sur la copie PC est hors périmètre. Sur la tablette, 267 dossiers directs non symboliques possèdent une entrée .git au premier relevé. Ce nombre ne prouve ni 267 dépôts distincts, ni 267 branches release disponibles. Le checkout server affiche 30 commits de retard sur sa référence de suivi locale avant actualisation ; ce relevé ne prouve pas l’état du remote. Étendre par lots après le premier succès. Inventaire avant action, résultats par cible (déjà cherchable, à créer, en cours, échec), gestion des homonymes, possibilité de reprendre sans doubler une indexation. Mesurer coût disque et mémoire et respecter les services d’embedding et les verrous. Le lot complet n’est terminé qu’après vérification sur tout le périmètre convenu ; un index « prêt » doit rendre une recherche effectivement adressable depuis la racine.

Depuis la racine avec le vrai TTY et le profil ChatGPT personnel, inventorier les dépôts autorisés, retrouver ou indexer « server » sur la révision choisie, chercher dans l’index depuis cette même session et ouvrir un passage. Question métier de lecture : suivre une route réelle de la déclaration au traitement et à un test s’il existe. Rendre les références du dépôt et de la révision et les chemins/lignes vérifiables. L’absence de test doit pouvoir être signalée. Ne pas changer le checkout de Lucie. Si la révision release est nécessaire, utiliser une vue ou un worktree distinct, vérifier la référence distante avant de dire « à jour ». Aucun push dans le projet professionnel.

Les 40 enfants Git directs comptés sur la copie PC ne constituent ni un inventaire récursif ni 40 index à reconstruire. Étendre par lots après le premier succès. Inventaire avant action, résultats par cible (déjà cherchable, à créer, en cours, échec), gestion des homonymes, possibilité de reprendre sans doubler une indexation. Mesurer coût disque et mémoire et respecter les services d’embedding et les verrous. Le lot complet n’est terminé qu’après vérification sur tout le périmètre convenu ; un index « prêt » doit rendre une recherche effectivement adressable depuis la racine.

## Identité de projet, membres et mémoire

Réutiliser le projet déclaré dans projects.json, ses dépôts/backends et l’association de tâche existante. Proposition : associer une racine canonique à un projet connu ; la session lancée là peut résoudre ou se voir proposer son handle. Un dépôt peut appartenir à plusieurs projets. En cas d’ambiguïté demander un choix, puis mémoriser le choix de session. Le chemin ne donne aucun droit. Rendre consultables les pairs réellement associés et visibles dans ce projet avec leur disponibilité. Éviter la diffusion à toute la machine et ne pas fusionner les conversations.

Oracle de coopération : deux sessions ordinaires lancées séparément à la racine retrouvent le même projet. A trouve un élément, dépose une fiche sourcée (cible, révision, chemin/lignes), découvre B et lui adresse une question. B reçoit le message, lit la source avec ses propres droits, répond à A. Une session neuve retrouve la fiche après fermeture sans recevoir l’historique du chat. Un autre projet ne reçoit ni présence, ni message, ni fiche sans partage explicite. Prouver séparément présence, livraison de message et persistance. Vérifier ce que la boucle du modèle voit effectivement.

## Conditions du premier essai

Consigne corrigée par Lucie : lancer une session TTY de test depuis sa vraie racine sur la tablette et la refermer à la fin. Utiliser les dépôts de la tablette. Garder les services de modèles distants habituels et les opérations de développement sur luciepc. Distinguer stockage effectif des index et calcul des embeddings. Utiliser le TTY natif, jamais le lanceur chat réduit à save_artifact. Prévol sans génération, outils effectifs, profil personnel seul, hôte jetable hors 7991, capture et trace privées avant modèle. Pas de secrets, de publication de code, de copies du corpus ni de bruts métier dans ce dépôt ; choisir une tâche de lecture et limiter le contexte aux pièces nécessaires. Un refus, une exigence de reconnexion ou une route non exposée est un résultat à diagnostiquer. La réussite requiert une recherche depuis la session parente sur la tablette et une preuve du SHA source. Un index préexistant sans provenance établie ne suffit pas. L’indexation de masse et la pile de mémoire ne sont pas des préalables au premier parcours.

Réutiliser le ticket de routage 2026-12-04-rechercher-un-depot-attache-depuis-le-parent.md sur la branche Recherche et le [ticket de lecture de mémoire](../../memoire/tickets/2026-11-21-l-equipier-ecrit-sa-memoire-mais-ne-la-relit-jamais.md). Pour le catalogue, voir extension/rag3weaver/src/daemon_host/projects.rs et projects_tests.rs. Les succès de branches isolées ne qualifient pas le binaire installé.

## Passer une revue à un pair depuis la même racine

[Note de conception « Se passer une revue entre sessions »](../visions/2026-12-04-partager-une-vue-de-revue.md)

Trois sessions Codex du même projet professionnel ont répondu le 4 décembre. La coordinatrice recoupe la base, la tête déjà relue et la nouvelle tête à chaque livraison. Un relecteur recrée une copie de la révision et y remet son banc de test. Un autre lit directement les objets Git aux SHA vérifiés et rend un bilan au pair qui lui a confié deux points. Ils commencent au diff et suivent parfois un appel hors du diff. Ces retours de pratique ne qualifient aucun raccord dans la Ruche.

Le projet doit pouvoir référencer plusieurs vues. Pour une revue, A transmet à B la référence d’une vue existante avec le dépôt, la PR, la base et la tête observées. B résout la même révision et lit avec ses propres droits, y compris si A a quitté son chat. Aucun checkout, rattachement ou index supplémentaire nécessaire quand la vue adéquate existe et est accessible. Si le worktree est modifié localement, distinguer son état vivant de la révision de PR. Pour un essai qui écrit des fichiers, isoler les sorties ou la copie de test. Aucune modification du worktree d’un pair à son insu.

Paramètre explicite de recherche dans les changements. Pour la PR entière, comparer l’ancêtre commun de sa vraie base et de sa tête à cette tête. Pour la contre-revue, comparer la dernière tête relue à la nouvelle. Conserver les SHA, signaler si l’historique a été réécrit, et conserver l’ancienne vue lorsqu’une PR avance. La branche de base d’une PR peut différer de release. Appliquer le périmètre des lignes modifiées avant classement et limite, pour la recherche exacte comme pour la recherche hybride. Rendre côté, révision, chemin et lignes, couvrir suppressions et renommages. Permettre de poursuivre explicitement dans toute la vue pour comprendre un appel. Le filtre de chemins de search_workspace et la lecture GitCommitSource sans checkout sont des briques relues, aucun filtre PR livré au TTY n’est attesté ici.

Une session ordinaire propose à un pair une revue ou la coordination d’un travail limité. Le pair peut accepter, décliner ou se retirer. La proposition précise vue, objectif et destinataire du résultat. Rendre l’accord et la livraison observables, sans rôle fixe dans le gabarit, transmission de droits ni prise de contrôle du chat. Un mandat de coordination n’autorise pas à pousser, fusionner ou publier une revue externe.

Témoin attendu sur dépôt jetable. A partage une PR avec B. B accepte et retrouve la même vue sans deuxième worktree. Une requête à limite 1 retrouve une ligne modifiée malgré une meilleure occurrence hors diff dans le même fichier. Une suppression se lit côté base. Après un nouveau commit, B recherche dans le seul incrément depuis sa revue, ouvre si besoin une définition inchangée puis rend à A un constat lié aux révisions exactes. Contrôler le refus hors projet et l’intégrité du checkout. Cette suite laisse prioritaire le premier parcours sur release depuis la tablette.

Pour le parcours mixte Codex et Ruche, reprendre la boîte adressée et la livraison Codex existantes. Vérifier les deux initiatives et leurs réponses dans les fils destinataires, comme décrit dans la note de conception ci-dessus.

## Premier test scripté du retour vers Codex

Le 4 décembre, révision 47a341a554, le test natif `a_codex_request_gets_the_teammates_reply_in_the_same_thread` échoue en 3,81 s (0 réussi, 1 échoué, 0 ignoré). Pour le rejouer, sélectionner ce nom dans la suite lib sur Linux avec `rag3db-native,code,daemon,openai-llm,token-count`. Il crée un dépôt, un hôte, un registre de pairs privé, un modèle local scripté et une fausse commande Codex isolée dans son propre processus.

Le contrôle direct de livraison par le raccord Codex trouve le UUID de test et dépose un message. Cette trace est effacée avant la demande. La demande identifiée comme venant du fil Codex ouvre le tour de la tâche. Le modèle reçoit la référence de vue dans le texte et appelle le vrai `send_to_session`, présent dans son catalogue. L’outil cherche `codex:reviewer-test` dans le registre des pairs et rend « no session named ». Le tour se termine sans dépôt de la réponse dans la file Codex. L’assertion ultérieure de corrélation n’est pas atteinte.

Ce test localise le manque au routage de cet outil. Il ne prouve ni l’ouverture d’une vue de PR ni le comportement d’un client Codex réel. Prochaine vérification après raccord au transport existant : repasser ce témoin inchangé, puis exercer l’initiative inverse et vérifier la réception effective des deux côtés. Aucun changement de produit, de session personnelle ni d’accès au projet professionnel pendant ce test.

Preuve privée sur luciepc : `~/.cache/rag3weaver-build/orchestration-search-code-04dec/codex-reply-witness-32g.log`, SHA256 `0a62bd0afabdc41829294517069de07a4596369942faea9c361aba2f59f57c0c`. Premier lancement refusé avant la file pour plafond du poste à 40 Gio, puis relance à 32 Gio. Validation `validation-te2xt_wp`.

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
