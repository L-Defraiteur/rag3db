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

## Premier parcours réel TTY tablette — bloqué sur fetch avant index

Rapport TTY du4décembre10-premier-parcours-reel-multi-depots.md, branche
codex/tty-multi-repo-preflight-04dec. Vrai lanceur Fish/profil ChatGPT personnel,
hôte temporaire41187, capture privée HD sur PC vérifiée avant génération, trace
active. Première méthode X11/Wayland refusée puis remplacement privé autorisé C7.
Une demande réelle,14événements LlmCall ; agent utilise découverte métadonnées et
contrôle du remote masqué, UN fetch release échoue «Could not resolve hostname».
Aucun SHA distant, index, recherche, passage de code, push ni repli HEAD/copie PC.
État HEAD/branche/suivi server inchangé. Tous nos processus de test sont fermés.

Cause fine non établie (DNS vs configuration SSH/accès sous gardes). Avant nouveau
modèle, C7 demande un contrôle local synthétique PC, aucune clé/config SSH privée
ni connexion au remote professionnel. Les trois pas ratés/conclusions reformulées
sont des relances natives distinctes, liées au ticket de conclusion existant, pas
une preuve du double rendu déjà corrigé sur branche. Aucun contournement ni correctif
produit dans ce rapport. Films/traces métier exclusivement privés sur PC, rien en Git.


## Contrôle SSH synthétique TTY du 4 décembre

Rapport docs/tty/04-12-2026/11-ssh-synthetique-sous-garde.md, source
7b4cfa17f3db8c793945e3f58fdd40ec7e21bdfc : 1/0/0 natif, confinement VERT.
Même expansion Host→HostName dans domaine ; copie synthétique extérieure refusée
par exécuteur et vrai run_command, HOME inchangé. Aucun SSH personnel, modèle,
connexion ni fetch. Refus DNS réel NON reproduit : chemin implicite/configuration
effective et cause fine restent inconnus. Rapport réel préalable a056ef2c19 séparé ;
trois runs/step_done après un seul fetch distincts du défaut de rendu TTY.
Aucun contournement du bac, nouvelle racine, correction runtime ou relance.
