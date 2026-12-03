# Fil ouvert tôt : diagnostic source, sans nouveau run

## Prise et preuves relues

Ticket porteur Banc : `docs/banc/tickets/2026-12-03-le-fil-ouvert-tot-ne-montre-pas-la-lecture-deleguee.md`, publié `ae794cfa7c`. Source rouge `a125b1dea8`, composition métier/live de Banc, indépendante des extensions tickets665. Lecture effectuée uniquement sur luciepc ; aucun run, build, archive, transfert tablette ni changement runtime.

Preuve PC existante `~/.cache/rag3weaver-build/banc-deployability-ide-20261203-a125b1dea8/live-thread-external.json` : ok=true, **14 items tool**, acteurs `chat:3dfe1a0a338a` et `analyste_deploiement`, deux runs parent/enfant ; read_file de l'analyste sur evidence/pusher-recopy.log présent. La capture de contrôle live-poll contient row=null ; navigation-progress indique verbose_clicked. Film et constat Banc : fil visible mais demande/report seulement, running=false. L'exécution et la projection API ne prouvent pas la réception/rendu du flux par cette page.

## Mécanismes établis dans le source a125

- `TaskThread.tsx` initialise manifest=null. load() lit GET /ide/teammate et affecte manifest depuis result.backend, puis appelle loadThread().
- L'effet onFlux commence par `if (!manifest) return` ; sans manifeste, aucun abonnement de cet effet. Ses dépendances sont manifest/task. Le handler onEtat(teammate_progress, parent/task) ne fait que setProgress, sans relire métadonnées/fil.
- `src/ide.rs` GET /ide/teammate retourne result.backend via host.tache(...).map(manifest). Le contrat source autorise donc un backend absent tant que cette tâche n'est pas trouvée, tout en retournant la boîte accessible. **La première réponse du rouge n'est pas enregistrée dans les pièces ici relues** : ne pas affirmer qu'elle était effectivement null.
- Après l'installation de l'abonnement, les événements hors tokens relisent loadThread() ; ils ne rafraîchissent pas systématiquement running. running=false ne prouve donc pas à lui seul manifest=null.
- L'effet de flux capture loadThread/load mais omet backend/verbosity de ses dépendances. Une closure de verbosité antérieure et un trou entre lecture initiale et installation du listener sont d'autres mécanismes à distinguer, pas des causes historiques attribuées ici.
- loadThread() n'a pas le garde de génération/page que le lecteur mailbox possède. Une réponse de fil tardive après changement de tâche/verbosité doit être éprouvée pour conserver l'isolation lors d'un futur raccord.

Conclusion bornée : une absence de découverte du manifeste peut laisser le fil sans abonnement ; le source établit ce mécanisme conditionnel. Les preuves relues ne fixent pas encore la chronologie de la première réponse. Aucun défaut de projection backend ou nouvelle cause runtime n'est déduit des seuls symptômes.

## Témoin discriminant et frontière du raccord à venir

Conserver la première réponse GET /ide/teammate et l'ordre lecture/inscription/événements si ces pièces existent déjà. Prochain témoin à publier : page ouverte avant disponibilité de la tâche/backend, puis démarrage réel et vrai read_file enfant retenu avant retour ; API/DOM doivent montrer mêmes acteur/run/call/chemin sans reload du juge. Séparer le cas backend absent initialement du cas manifeste déjà connu mais événement survenu avant installation du listener. La valeur de running vient de l'état hôte relu, pas d'un booléen inventé depuis un événement.

Plus petit raccord candidat, non implémenté : assurer la découverte/rafraîchissement par un signal de cycle de tâche déjà scoped parent+task, indépendant du manifeste enfant, puis conserver l'abonnement de manifeste précis et une relecture fermant sa fenêtre d'installation. Grouper les relances ; pas d'écoute large qui mélange les tâches, pas de polling du juge, pas de reload pour masquer la perte. Les réponses et timers doivent rester liés à la page/tâche/verbosité courantes.

Contrôles à préserver : autre tâche sur même backend, changement de page avec ancienne réponse retardée, capability=false, vrais IDs/API, arrêt/unmount et absence de relance tardive. Préserver useAnchor/ancre/carte ACK et flux de reconnexion ; aucune réservation ou édition UI lancée par cette seule note. Banc garde fixture/film/premier rouge, Archi coordonne le raccord partagé après cause/témoin, sur PC uniquement. Les démos métier et source41 qualifiées restent distinctes de ce nouveau rouge.
