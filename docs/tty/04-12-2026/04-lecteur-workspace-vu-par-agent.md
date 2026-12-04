# Lecteur documentaire workspace vu par l'agent : témoin avant raccord

## Reprendre

PC : /home/lucied/git_workspaces/tty/21-11-2026-tty-card, branche
codex/tty-workspace-reader-witness-04dec, basef6104a2f27. Le worktree et la branche
format-probe sont conservés sans changement. Target propre déjà utilisé par ce
worktree : ~/.cache/rag3weaver-build/target-cx-tty-wt/21-11-2026-tty-card-crate.

Ticket existant : docs/tty/tickets/2026-12-04-lire-les-familles-documentaires-sur-octets.md.
Bibliothèque/worker22cc qualifiés ne prouvent pas l'offre d'un outil produit.

## Coordination et témoin

ED garde catalogue/indice d'arrivée, CP réserve tests/read_file_attachment_contract.rs
pour ReadFileNode et ne modifie aucun runtime partagé. TTY ne modifie ni code_tools,
code_nodes, agent_adapters, teammate_tools ou agent.rs : seul nouveau témoin
teammate_tests/workspace_document_reader.rs et sa déclaration de module.

Le vrai hôte ouvre une tâche jetable ; XLSX dans son workspace, aucune création
ou import de backend de données. Le double ne fournit que la génération :
list_files réel, observation du catalogue final, sélection parmi les définitions
réellement présentes, appel du lecteur si offert, puis contrôle hors workspace.
L'absence de lecteur est un blocage observable, jamais un prétexte pour forger
un appel non offert ou imposer create_backend. Contrat candidat limité aux noms
existants document_range/read_document s'ils sont réellement offerts avec path ;
tout autre schéma nécessitera coordination, pas une adaptation silencieuse.

À qualifier dans l'ordre : XLSX/repères, hors périmètre, puis autres formats selon
scope/warnings documentés. Arrêt au premier rouge ; si offre absente, les contrôles
de contenu, refus et matrice restent non joués. Aucun Vertex/déploiement.
