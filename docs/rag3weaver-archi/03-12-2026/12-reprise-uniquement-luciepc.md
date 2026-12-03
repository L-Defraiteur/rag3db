# Reprise Archi uniquement sur luciepc

## Ordre et sauvegarde

Lucie ordonne l'arrêt du travail sur lucie-tablette : sauvegarder, puis commandes de projet, worktrees, targets et films uniquement sur luciepc. Aucun nouveau run/build/archive ni transfert de preuve vers tablette pendant cette sauvegarde. Aucun worktree ou fichier personnel supprimé. Les copies préexistantes sur tablette sont conservées, pas des emplacements de travail.

Les 17 worktrees Archi du 3 décembre inspectés étaient propres. Leurs 17 HEAD ont été comparées à ls-remote depuis PC : zéro différence. Le travail courant avait déjà été poussé ; pas de commit privé à publier par inadvertance. Les modifications personnelles de l'arbre principal n'ont pas été commitées.

Sauvegarde privée par copie de fichiers préexistants vers PC, sans création d'archive : `~/.cache/rag3weaver-build/archi-sauvegarde-tablette-20261203/`, permissions 0700. Sous-dossiers :

- `modifications-personnelles/` : 26 fichiers / 374895 octets, comprenant le .gitignore modifié et les chemins personnels déjà signalés de l'arbre principal (maquettes, deux documents orchestration, lucie-tmp). Origine principale tablette HEAD `fb21c84048e008ae75572660ac3f1fa60d0bd149`, arbre personnel conservé tel quel. Aucun contenu personnel ajouté à Git par cette sauvegarde.
- `preuves-preexistantes/` : 718 fichiers / 15037115 octets, 65 éléments Archi existants (47 fichiers directs, 18 dossiers), sans target. Les emplacements canoniques de preuve sur PC sont conservés ; cette copie privée ne les écrase pas.
- `heads-distants-verifies.json` : relevé des 17 têtes et résultat sans écart.

Vérification rsync à blanc avec comparaison de contenu : zéro différence pour ces deux copies. Aucun chemin .env/.vault rencontré dans les dossiers personnels sélectionnés ; leur contenu n'a pas été lu. Aucune copie unique restante sur tablette identifiée **dans ce périmètre contrôlé**. Les autres espaces personnels/sessions ne sont pas déclarés inventoriés.

## Chemins de reprise sur PC

Tout chemin ci-dessous est sur **luciepc**, sous `/home/lucied/`.

| Périmètre | Worktree PC | Pin qualifié ou documentaire |
| --- | --- | --- |
| Architecture du modèle ticket / suivi courant | `~/git_workspaces/archi/03-12-2026-ticket-model-architecture` ; branche `cx-archi-reprise-pc-03dec-r1` | Parent documentaire `c786254df7448cbae06bf82d5d744b8cb706a6fc`, plus le présent passage de relais poussé sur la branche personnelle. Lire rapport11 et ticket lié. |
| Colonnes et recherche commune | `~/git_workspaces/archi/03-12-2026-ticket-board-search` | Source figée `66543032dff640a0a4a8bb8c44a0477e4aef746a`, docs/preuves `ee96b0b023`, rapport10. |
| Filtres de création déclarée | `~/git_workspaces/archi/03-12-2026-ticket-filters` | Source figée `664f5b998c9c271177e99900205fc7f3c4649f9d`, docs `2a8ecac702`, rapport09. |
| Lecture initiale Markdown | `~/git_workspaces/archi/03-12-2026-ticket-tools` | Source figée `391aa573efacf094cc6c687de81c4cf67cad2797`, docs `337cf00186`, rapport08. |

Le target de travail préexistant est uniquement sur PC : `~/.cache/rag3weaver-build/archi-witness-close-02dec-target`. Rien n'y a été relancé pour cette sauvegarde. Les preuves existantes `archi-ticket-{tools,filters,board-search}-proofs-v1` sont sur PC, ainsi que live/routage et anciennes preuves sous leurs chemins documentés. Ne plus recopier de nouvelles preuves vers tablette. Aucun film détenu par Archi n'est à générer ou poursuivre sur tablette ; les films Banc restent sous sa propriété, désormais PC seulement.

Pour accéder au worktree courant : connexion SSH à luciepc puis `cd ~/git_workspaces/archi/03-12-2026-ticket-model-architecture`. La branche personnelle de reprise et son HEAD distant sont vérifiés après push ; pas de bascule dans l'arbre principal de Lucie. Les règles de poste, SDK épinglé, rouge avant vert et qualification sur SHA exact restent applicables aux futures actions déjà autorisées. Le transfert ne vaut ni nouveau GO de run ni dépôt/merge.

## État fonctionnel à préserver

Les prototypes391/664/665 restent distincts de la cible métier déclarée (rapport11). Le ticket acteurs/historique/gabarit est ouvert ; aucune migration ou création de modèle au READ. La composition Banc d81+391 qualifiée `41a026b6c9`/preuves `6efd90eed1` est séparée de sa passe métier/live ; aucun doublon de composition ni vert transféré. Raccord runtime coordonné chez Archi si nouveau rouge enfant, sur PC uniquement. Aucun travail supplémentaire lancé dans le cadre de ce passage.
