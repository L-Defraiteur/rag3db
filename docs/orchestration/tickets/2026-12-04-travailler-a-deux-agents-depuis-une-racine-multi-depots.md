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

## Premier témoin natif Archi projet/présence — prépublication

Fixture luciepc, branche codex/archi-project-presence-witness-04dec, basec21cb3b5a2.
Deux vrais processus TTY ordinaires --plain sur hôte natif jetable, conversations
nommées explicitement (collision d'horloge hors de ce juge), même cwd racine
horsGit contenant2dépôts Git synthétiques. Aucun --repo ni projet injecté.
projects.json existant déclare deux projets partageant cette racine et repo-a ;
aucun champ/API nouveau. Le modèle Callback local ne simule ni sélection ni
coopération ; ses GenOptions.tools et frontières réelles sont capturées.
Une tâche de contrôle seule vérifie set_task_project, sans affecter A/B.
Premier invariant : le démarrage doit résoudre/proposer les projets déclarés,
pas laisser une association implicite silencieuse sans choix. Arrêt au premier
rouge ; pairs/adresses/livraison NON ATTEINTS si ce maillon manque.
TTY reste seul sur le vrai lancement tablette, mémoire garde ses imports ;
aucun produit partagé, UI, donnée pro, LLM réel, file ou déploiement.

## Reprise Archi après dépendance du cache — 4 décembre

Source 00f4a33fae : commentaire include! seul corrigé, assertions inchangées. Nouveau refus de compilation E0277 (ToolDef non Serialize et String + &String), déjà présents au journal E0753 conservé. Aucune session ni invariant produit atteint ; arrêt sans autre correction. Voir [rapport 18](../../rag3weaver-archi/04-12-2026/18-reprise-du-temoin-projet-presence.md).

## Prépublication Recherche : contrôle d'inscription concurrente isolé

Base historique9862db9571, témoin nativeTTY laissé à Archi. Deux appels directs
attach_with(false), UNE racine non Git factice, mêmes config/hôte. Sonde
cfg(test) après création du dossier et avant copie du manifeste ; contrôleur
hors section critique retient le premier et fait arriver le second. Aucune
attente de deux entrants dans le verrou, aucun nouveau verrou produit.
Capturer avant assertions les deux retours/résolutions, état prépublication,
inscriptions/bases et indexings=0. Oracle deux acceptations/même identité/
une inscription. Même fichier test à rejouer ensuite sur base Recherche,
seulement APRÈS conservation et diagnostic du premier résultat. Pas de
remove, index métier, modèle réel, Sairen, TTY natif ou correctif runtime.

Premier contrôle isolé historique a35184023d : **0/1/0,0.42s,rc101**.
Sonde atteinte : dossier présent/manifeste absent/0inscription. Second appel
sur même racine et config rendu en13ms AVANT libération du premier, refus
existe-déjà. Après libération : premier accepté,1inscription/1base/indexings0.
Observation sauvegardée avant assertion ; ELF et bruts archivés avant passage
à la seconde base. Cause discriminée : décision d'absence périmée sur création
concurrente, pas homonymie ni writer/index. Aucun remove/rejeu historique.
Le même contrôle est maintenant préparé sur Recherche avec son verrou déjà
existant ; pas de nouveau mécanisme de synchronisation produit.
