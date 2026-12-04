# Base explicite du futur témoin TTY concurrent — préparation seule

Worktree personnel PC
`/home/lucied/git_workspaces/recherche/04-12-2026-tty-concurrent-base`,
branche `codex/recherche-tty-concurrent-base-04dec`.
Parent75e679cc3c73c1904302f06470f7365ec8616c69, descendant de la source
qualifiée du mécanisme e85a2b9f3dd43c5a6e4bf18f42d898bd045772b4 et de b5b19ed340.
Entre e85 et ce parent : docs seules, aucun changement Rust.

## Portage unique et identité du témoin

Source du témoin concurrent :9862db9571b5ebba80e7b2ba1fffb1b9886bb890.
Ancêtre commun avec Recherche :d5beef3300d43ff3155ad9dcd2a75409dd3e7bda.
Deux seuls fichiers de test portés, octets exacts de9862 :
- daemon_host/projects_tests/ordinary_sessions.rs ;
- daemon_host/projects_tests.rs, seulement la déclaration include! ajoutée
  par rapport au parent Recherche, reste du fichier identique.

Filtre natif complet :
`daemon_host::projects_tests::ordinary_sessions::ordinary_sessions_offer_the_declared_projects_before_implicit_assignment`.
C'est le CONCURRENT : deux enfants sont démarrés sans barrière séquentielle
entre leurs ouvertures. Aucun ARCHI_PROJECT_SEQUENTIAL du contrôle bfdf
importé, aucune assertion modifiée, aucun correctif de choix de projet.
Le fichier complet identique est une garantie plus forte que la seule
comparaison des lignes assert. Hashes/OID/taille dans l'audit joint.

API projets/tâches, helper hote et LLM, Cargo.toml/lock et main/client TTY
comparés : mêmes OID9862/parent Recherche. projects_tests.rs du parent n'avait
aucune édition à préserver depuis l'ancêtre commun : pas de conflit de
portage. Les17autres chemins modifiés sur la branche9862 depuis cet ancêtre
(progression, recherche, prompts, e2e...) ne sont PAS importés. Les témoins
et primitives Recherche existants restent tels quels. L'audit protège tous
les fichiers hors docs et deux fichiers entrants, modes/gitlinks compris.

## Frontières et état non qualifié

Aucun changement produit de cette préparation. Ni fusion de branche Archi,
ni réveil99aed, UI ou correctif hôte supplémentaire. Les sondes cfg(test)
du contrôle isolé déjà présentes dans le parent restent héritées ; elles
ne sont activées que par leur propre test, pas par ce témoin TTY.

**Non bloquant pour transmettre la base :** portage syntaxique à dépendances
statiques identiques, mécanisme e85 hérité, témoin et assertions exacts.
Aucun conflit sémantique identifié à la lecture ; aucune adaptation demandée.
Cela ne vaut pas une compilation réussie.

**Bloquant pour qualifier le parcours :** aucun Cargo/build/test/lanceur TTY
exécuté ici, aucun target créé ou réattribué. Le sous-module codeparsers
reste au gitlink82df8c08f833fb6fe4a1362dfba7c7288bc7c27f, non matérialisé
dans ce nouveau worktree ; préparation locale exacte à faire par le porteur
avant compilation. Les anciens worktrees/branches/preuves restent conservés.

Pour relais C7 vers Archi : prendre le pin publié de cette branche et le
filtre ci-dessus. Archi garde l'exécution native APRÈS son contrôle de choix
de projet et son créneau autorisé. Reconstruire son binaire TTY et son hôte
sur sa source figée selon sa recette ; ne pas réutiliser un binaire historique
pour tester le mécanisme de cette base. ARCHI_TTY_BIN pointe ce binaire
source-attesté, ARCHI_PROJECT_EVIDENCE un nouveau chemin privé. Ce rapport
n'accorde aucun nouveau run et aucun vert n'est transféré des contrôles isolés.

## Conservation

Préparation PC seulement ; aucun accès Sairen, modèle, index, service,
suppression, changement de branche d'un worktree existant ou file. Aucun
message interfil direct envoyé : paquet prêt pour le relais C7 existant.
Audit public joint : tty-concurrent-base-audit.json ; copie privée conservée
sous ~/.cache/rag3weaver-build/recherche/tty-concurrent-base-preparation-13.
L'identité du pin final est celle vérifiée distante lors de publication.

## Pin source publié pour relais C7 vers Archi

**a19cb9195624d0ae0d9c2545efc76553ead9f073**, distant vérifié sur la branche
codex/recherche-tty-concurrent-base-04dec. Témoin ordinary_sessions.rs exact,
SHA256 `d29544aaf95d510cd2662f9eee65214f33b2e6ee855e0ba137dc2d751de694b0`.
7755entrées protégées vérifiées mode+OID sans différence. Premier vérificateur
Git arrêté sur noms échappés ; correction du lecteur en chemins NUL, pas du
témoin ; aucun conflit sémantique ou assertion modifiée.
Paquet de relais privé PC : tty-concurrent-base-preparation-13/handoff-to-archi.md.
Aucun message interfil direct envoyé ; C7 relaie via le transport existant.
