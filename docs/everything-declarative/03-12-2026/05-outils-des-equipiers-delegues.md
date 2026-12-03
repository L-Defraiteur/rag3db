# Outils réellement accessibles des équipiers délégués — 3 décembre 2026

## Source et contrat

Source qualifiée **459a9ffcc725a33f76ccec1c86bd49b7259898dc**, branche
`cx-ed-delegated-tools-r2`, master frais b598e3a3e23f0bf6fa3b2abfd8c1d4396af03fa7.
[Ticket produit](../tickets/2026-12-03-un-equipier-de-code-delegue-perd-les-outils-accessibles-de-sa-tache.md).
Mandat Lucie : défaut produit indépendant de L1/Usage, puis dépôt ordinaire.

| Entrée | Outils exécutables et annoncés |
|---|---|
| `tools` omis | Catalogue autorisé réel du backend/workspace de la tâche |
| `tools: []` | Aucun outil, même si le rôle en déclare |
| Rôle spécialisé | Borne supplémentaire, y compris sa liste vide |
| Liste explicite | Intersection de la demande, du rôle et du catalogue réel |
| Port `tools` | Remplace la configuration ; même intersection, [] reste vide |
| Nom absent du catalogue | Refus avant l'appel backend |

Le catalogue passe par BackendTools, DeclarationTools et OutilsDuChat existants,
avec leurs gardes, empreintes et vues/imports autorisés. Pas de nouvelle racine,
permission, source de données ni porte de commande. `TurnInput.tools` conserve
la distinction omission/vide ; listes mal formées refusées.

Dry-run : liste ou rôle statiquement borné lecture seule (ou []) peut appeler
le modèle ; omission générale et port tools câblé restent des effets remplacés.
Le backend vérifie aussi politique, harnais, hooks et snapshot_safe du graphe
réel : nommer un outil d'édition read_file ne le rend pas lisant. Le garde
commun reading_graph est factorisé depuis reads_only, sans inventer une seconde
politique de backend.

## Rouge avant correctif

- Harnais cfa6 : compilation refusée, helper sous cfg openai-llm/import inutile ;
  correction du témoin seul, log red conservé.
- Harnais 8cec : onze refus avant scénario (commands=off gardait run_commands,
  trois arêtes Mermaid sans label) ; fixture corrigée, red2 conservé.
- **Produit de001f58e5 : 5 verts/6 rouges/0 ignoré, 6,73s**. Omission sans
  catalogue, liste vide du rôle contournée, appel absent du catalogue affiché,
  classification rôle et port tools en dry-run : vrais défauts observés.
- Correctif931 : 10/1/0 ; la fixture exigeait une copie mais gardait le mode
  sur place. Déclaration copy et assertion de racines distinctes, sans affaiblir
  le juge principal intact. d152 donne 11/0/0.
- 2080 intermédiaire : 11+5+1 et features9 acquis, historiques uniquement.
- **Contre-exemple73b675 : 0/1/0, 2,15s**, outil nommé read_file mais graphe
  d'édition exécuté par dry-run. Garde des effets réels corrigé après ce rouge.
  Le premier lanceur --exact mal placé est conservé séparément, non qualifiant.

## Qualification de 459a9ffcc7

| Étape | Verdict |
|---|---|
| 12 juges `daemon_host::delegated_tools_tests::` | 12/0/0, 3,55s |
| Régressions `daemon_host::agent_turn_tests::` (B1 compris) | 5/0/0, 0,81s |
| Nature `dataflow::agent_turn_node::dry_run_tests::` | 1/0/0 |
| check_features | TÊTE exacte, ARBRE propre, 9/9 |
| required_suites.sh | Aucune suite supplémentaire imposée par les chemins |

Le modèle est synthétique, les appels d'outils ne le sont pas : ouverture
réelle du backend de code et de sa tâche copiée, read_file, grep_files puis
edit_file ; fichier effectivement modifié dans la copie, principal inchangé.
Refus hors catalogue, sortie de workspace, commandes absentes, rôles, liste
vide et port tools sont jugés par catalogue envoyé au modèle et réponses
réelles, pas par le seul statut finished. Aucun fournisseur payant appelé.
Pas de lib entière auteur, navigateur global ou train rejoué manuellement.

Poste CPU luciepc, 32GiB, swap0, j8, SDK du magasin2589 épinglé et identique
avant/après. Aucun rebâti/remplacement de SDK. Target de session connu repris
par garde réelle, ménage local par helper commun (31135→3894Mio, dépendances
tierces gardées), puis target final22908182528 octets, sous32GiB.
Dernier scope validation-wxw8kyo7 **VERT/code0/restes[]/nettoyé**. Les scopes
rouges historiques restent rouges. Scan indépendant exe/cwd trouvé vide,
champs globaux illisibles/disparus consignés ; aucune absence FD/GPU déduite.

## Preuves

PC : `~/.cache/rag3weaver-build/journaux-ed/delegated-tools-20261203-r2`.
Copie locale : `~/.cache/rag3weaver-build/delegated-tools-20261203-r2-local`.
**119 fichiers**, tailles/SHA réhachés localement, zéro écart ; manifeste
**fa3d08118c3fc0a1ebf9f01ddca81e0f449c0cafc25fdfe02f56eedc903fe6f9**.
[Manifeste portable](delegated-tools-proof-manifest.json). Les jetons des reçus
privés ne sont pas publiés dans Git. Logs rouges, verts, scripts de recette,
SDK pins, états des scopes et quiescence sont conservés sans repeindre les étapes.

## Coordination et reprise

Archi figeait son live1db, non déposé et lié à l'arbitrage ancre/carte.
La préparation r1/69c3 qui le composait est conservée mais non qualifiée/non
à déposer. **r2 repart du master seul** ; aucune branche Archi ou TTY modifiée.
Pas de parent live/edab/Usage importé indirectement. Le futur raccord Archi
TurnContext/turn_in réutilisera cette politique ; zones partagées signalées.
Archi porte le routage document_range explicite vers backend créé et son
classement erreur, TTY l'oracle concession : aucun vert de ce lot ne qualifie
ce défaut distinct. L1 et lecteur139 restent hors de ce lot.

Source locale : `/home/lucied/git_workspaces/rag3db-cx-ed-delegated-tools-r2`,
branche `cx-ed-delegated-tools-r2`, HEAD459a9ffcc7 propre et figée.
Source PC : `~/git_workspaces/ed/03-12-2026-delegated-tools-r2`, même SHA,
sous-module codeparsers82df8c08f833fb6fe4a1362dfba7c7288bc7c27f.
Target conservé : `~/.cache/rag3weaver-build/target-ed-design-reader-env`.
Preuves/docs : branche distincte `cx-ed-delegated-tools-proofs-r2`, WT local
`/home/lucied/git_workspaces/rag3db-cx-ed-delegated-tools-proofs-r2` ; son HEAD
n'est pas la tête Rust qualifiée. Dépôt ordinaire demandé sous ID
`ed-delegated-code-tools-03dec`, témoin omission, suite lib, sans parent.
Vérifier queue/log/returned/landed ; pas de clôture avant résultat officiel
et ascendance du pin intégré. Sur rouge, préserver et diagnostiquer avant
reprise ; ne pas redéposer une tête identique.
