# Carte d'index — contrat relu et témoin préparé

## Prise et frontière

Ticket unique orchestration `2026-12-04-montrer-au-modele-la-progression-publiee-de-l-index.md`, sections identité 9707cbf252 et surveillance afca003088. Ces contenus sont repris ici octet pour octet avant addendum. Base master fraîche d5beef3300, worktree PC `/home/lucied/git_workspaces/ed/04-12-2026-index-card-identity`, branche `codex/ed-index-card-identity-04dec`. Le principal de Lucie n'a pas été modifié.

ED prend le rendu IDE de l'identité de la carte. Recherche possède la résolution racine/nom/manifeste et les handles désambiguïsés ; Archi le suiveur/destinataire et la notification finale. Le relevé de leurs fils montre ces chantiers actifs et séparés. **Aucun accord sur de nouveaux champs de reçu n'est déduit de ce relevé.** Aucun diff sur leurs fichiers ni sur le rendu partagé n'a été appliqué.

## Contrat actuel et manque vérifié en source

`worktrees.rs::carte_si_avance` ne publie que kind, sujets, repo (id backend), manifest et titre. Il résout son titre dépôt/branche depuis espace_du_manifeste au moment de la carte. Ni racine source, ni identité distante assainie, ni instantané explicite de branche/commit de lancement dans ce reçu. `UiDuTour.tsx::CarteAvancement` affiche ce titre et progresse depuis le flux, indépendamment de RagDesDepots lors d'une réouverture. Le type UiComposant de host.ts ne contient pas l'identité demandée.

Le contrat à arrêter avec Recherche/Archi doit transporter l'identité de l'exécution, pas relire la branche courante depuis la page : racine effectivement indexée, libellé/handle du catalogue autorisé, identité GitHub assainie si disponible, branche observée ou commit court détaché. Les noms JSON restent à convenir ; aucune seconde identité locale au client n'est créée. Le manifeste ne remplace jamais la racine. Progression/verdict ne doivent pas écraser cet en-tête.

## Témoin visuel avant correctif

Nouveau fichier isolé `src/daemon_host/worktrees_index_card_identity_tests.rs`, **non déclaré dans les modules, NON COMPILÉ, NON JOUÉ**. Aucun rouge visuel ni vert revendiqué. Il reprend le parcours navigateur effectif du témoin existant : atelier depuis un autre dossier, attach_worktree par modèle scripté, vraie carte sous l'appel, verdict, réouverture ; ajoute une assertion du chemin source exact dans la carte et dans la carte relue, avec traces DOM. Il ne propose aucun champ JSON nouveau et ne corrige aucun produit.

Avant déclaration/exécution : arrêter le reçu commun avec Recherche et Archi, coordonner la ligne de déclaration de module et les fichiers partagés, puis remplacer/épingler explicitement tout fournisseur de la fixture par un double borné. Aucun appel de fournisseur réel autorisé. L'ancien hote_garde_avec ouvre un hôte isolé, mais cela ne suffit pas à attester ses embedders : aucun lancement sur cette seule base.

La suite demandée reste à compléter après le premier rouge : barrière contrôlée de phase initiale, deux worktrees homonymes depuis un parent, succès/partiel/échec puis réouverture, non-Git, Git sans distant, HEAD détachée, changement de branche après lancement, distant contenant de fausses informations de connexion pour prouver leur absence du DOM. Pas d'URL réelle ni secret lu. Captures/films sur PC sous le journal du témoin, jamais en Git. Arrêt au premier rouge ; pas de correctif UI avant sa conservation.

## Raccord TTY recensé

Propriétaire TTY, crate `extension/rag3weaver/tty`. `tty/src/vue.rs::trame`, branche ToolCallFinished, conserve résultat/extrait et compteurs d'appel mais ne rend pas le composant index_progress comme l'IDE ; pas de consommateur équivalent trouvé dans ce fichier. La parité ne peut pas être déclarée depuis le seul type UiComposant. À coordonner avec TTY : projection du même reçu d'identité vers ses lignes visibles et relecture historique, sans refaire un catalogue ni une autorité de cible. Aucun diff TTY ici.

## Surveillance — recensement hôte, sans raccord

Source : Backend garde des WatchHandle, mount_watches lance les observateurs depuis les déclarations, stop_watches les arrête. WatchHandle expose name/stats/stop ; Scanner expose paused et stats. Backend::index_states publie des états de montres, y compris dans sa voie busy ; témoin existant a_vanished_root_pauses_the_watch_and_keeps_the_index. Ces mécanismes sont distincts du compteur de première indexation.

Le fait que manifest.watches soit non vide ne prouve pas l'activité effective. Avant UI/actions partagées, le propriétaire hôte doit préciser l'état confirmé actif/pausé/inconnu/non applicable, sa fraîcheur et la portée de l'observateur. Il reste à établir une capacité publique commune de lecture et activation/pause, contrôlée sur le handle autorisé et sur le partage entre tâches. mount_watches/stop_watches internes ne sont pas un contrat agent déjà exposé ; stop_watches global n'est pas assimilé à une pause autorisée sur une seule cible. Ne pas piloter une montre parce qu'elle est découverte.

Aucun observateur démarré, arrêté ou modifié. Aucun accès Sairen, fournisseur, réseau externe, déploiement, service, test ou build lancé pour ce recensement. Aucun bundle rebâti : pas de correctif UI.

## Reprendre

Point de coordination précis pour l'orchestration : demander le pin de reçu/identité commun à Recherche et l'accord de conservation de cet instantané au suiveur Archi ; transmettre à TTY le même contrat avant sa projection. ED conserve seulement ce nouveau fichier de témoin et ce rapport. Les fichiers à réserver ensuite sont UiDuTour.tsx, type UiComposant de host.ts et, après accord, le producteur de reçu ; aucun verrou exclusif pris sur ceux-ci. Première exécution : source figée/publiée, poste commun borné, Chrome local privé et doubles explicitement vérifiés, premier rouge conservé. Pas de preuve de rendu encore disponible.

## Précision de Lucie — raccourcis contextuels (87daab689d)

Le principe couvre tout résultat d'outil ou carte : un descripteur d'action hôte peut lier l'objet, l'opération et ses paramètres fixes, puis déclarer le schéma des seuls paramètres encore libres. Sans entrée libre, call_shortcut(handle) suffit ; ce nom reste une proposition. Modèle, IDE et TTY appellent la même opération sous leur propre identité, sans rechercher un autre outil/ID ni simuler le DOM.

La référence de recherche d'une cible et le handle d'une action liée sont distincts. L'hôte doit revérifier l'autorité courante, la portée, la révocation et les paramètres ; la connaissance du handle n'accorde aucun droit ni approbation. Pas de substitution de cible ; rappel d'une pause idempotent, pas un toggle. Un accord humain ne devient pas auto-approbation du modèle. La surveillance est le premier témoin proposé de ce contrat, **pas un préalable de plateforme au témoin visuel de racine/identité**.

Aucune implémentation de raccourcis ni nouveau système d'actions commencé ici. L'attente du témoin visuel concerne uniquement l'identité commune avec Recherche/Archi et son montage sans fournisseur réel, pas une plateforme d'actions. Les relevés les plus récents montrent Recherche toujours sur la résolution canonique et Archi sur les notifications : leurs verts ne qualifient pas un reçu d'identité pour l'UI. Le fichier visuel reste préparé/non joué ; aucun correctif de rendu partagé.
