# Outils réellement accessibles des équipiers délégués — 3 décembre 2026

**Historique R3** : ce dépôt a été rendu pour conflit documentaire à11:53:54.
La [reprise R5 et le redépôt qualifié](07-repose-outils-apres-conflit-readme.md)
sont le point de reprise courant.

## Source et contrat

Source qualifiée **d7bde1f62c03c84eb5c90afaca0e86158ce3cdac**, branche
`cx-ed-delegated-tools-r3`, master frais b598e3a3e23f0bf6fa3b2abfd8c1d4396af03fa7.
[Ticket produit](../tickets/2026-12-03-un-equipier-de-code-delegue-perd-les-outils-accessibles-de-sa-tache.md).
Mandat Lucie : défaut produit indépendant de L1/Usage, puis dépôt ordinaire.
**Dépôt accepté à 11:25:05 : ed-delegated-code-tools-2**, témoin omission,
suite lib, sans parent ; en file au contrôle, pas encore de pin landed.

La première tête459a9ffcc7 avait ses18 tests et features9 verts mais le
pousseur a refusé la mise en file à11:16:39 : un message de commit nommait
une session. Nouvelle branche/WT, historique condensé sans ce message,
aucun force-push. Audit10533 entrées mode/type/OID : seul le ticket diffère
de459a, produit strictement identique. Qualification entièrement rejouée
sur d7bde1f62c, pas attestation simplement réassignée.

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
| 12 juges `daemon_host::delegated_tools_tests::` | 12/0/0, 12,13s |
| Régressions `daemon_host::agent_turn_tests::` (B1 compris) | 5/0/0, 1,19s |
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
tierces gardées), puis target final30365876224 octets, sous32GiB.
Dernier scope validation-kx5jiuff **VERT/code0/restes[]/nettoyé**. Les scopes
rouges historiques restent rouges. Scan indépendant exe/cwd trouvé vide,
champs globaux illisibles/disparus consignés ; aucune absence FD/GPU déduite.

## Preuves

PC : `~/.cache/rag3weaver-build/journaux-ed/delegated-tools-20261203-r3`.
Copie locale : `~/.cache/rag3weaver-build/delegated-tools-20261203-r3-local`.
**35 fichiers**, tailles/SHA réhachés localement, zéro écart ; manifeste
**34f89b258f52aaf6fa18e798be1b5e60b055852045ae603614863dc6f68e02c8**.
[Manifeste portable](delegated-tools-r3-proof-manifest.json). Les rouges historiques et la première qualification restent séparément conservés :
paquet r2,119fichiers, SHA fa3d08118c3fc0a1ebf9f01ddca81e0f449c0cafc25fdfe02f56eedc903fe6f9,
[ancien manifeste](delegated-tools-r2-proof-manifest.json), rapport initial661c99590c.
Les deux rouges dry-run prouvent modèle joué et tentative d'appel à un outil
qui peut écrire ; aucune écriture physique réussie n'est déduite du seul
trace.outcome=ok. La réussite physique d'édition autorisée et l'intégrité du
principal sont jugées séparément par le premier témoin sur les vrais octets.
Les jetons des reçus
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

Source locale : `/home/lucied/git_workspaces/rag3db-cx-ed-delegated-tools-r3`,
branche `cx-ed-delegated-tools-r3`, HEAD459a9ffcc7 propre et figée.
Source PC : `~/git_workspaces/ed/03-12-2026-delegated-tools-r3`, même SHA,
sous-module codeparsers82df8c08f833fb6fe4a1362dfba7c7288bc7c27f.
Target conservé : `~/.cache/rag3weaver-build/target-ed-design-reader-env`.
Preuves/docs : branche distincte `cx-ed-delegated-tools-proofs-r3`, WT local
`/home/lucied/git_workspaces/rag3db-cx-ed-delegated-tools-proofs-r3` ; son HEAD
n'est pas la tête Rust qualifiée. Dépôt ordinaire accepté sous ID
`ed-delegated-code-tools-2`, témoin omission, suite lib, sans parent.
Vérifier queue/log/returned/landed ; pas de clôture avant résultat officiel
et ascendance du pin intégré. Sur rouge, préserver et diagnostiquer avant
reprise ; ne pas redéposer une tête identique.


## Réserves de future union du routage enfant

RO Archi sur459, applicable au produit identique d7b : conserver turn_in après
la construction de l'input, inner dyn (pas &self.inner), in_task venant de
l'autorité de la tâche ORIGINE lorsque la cible est un backend créé, et
ajouter les defs_with_created_backends existantes AVANT selected_tools.
Catalogue publié et porte d'exécution doivent rester les mêmes. Ce sont des
réserves de composition avec son raccord TypedTurnContext46ffa64e04, pas des
rouges observés sur ce lot master autonome. Aucun vert de la concession TTY
ou du live n'est déduit ; union future à qualifier, sans deuxième routage.
