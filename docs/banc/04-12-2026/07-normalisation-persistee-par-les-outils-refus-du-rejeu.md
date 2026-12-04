# Normalisation écrite et relue par le double ; rejeu refusé

## Résultat

Source exécutée `2a2f60e5e57f1cc8a9d588d75dd42dd5642cd5b3`, branche
`codex/banc-persisted-normalization-04dec`, worktree PC
`/home/lucied/git_workspaces/banc/04-12-2026-persisted-normalization`.
Témoin `scripted_agent_persists_reads_and_replays_normalization` :
**0/1/0, 5,62 s, rc101**. Arrêt au premier rouge ; aucun rejeu après diagnostic.

La chaîne antérieure n'était pas déjà prouvée : TTY `9eaaf77557` exécutait le
TRANSFORM en ligne ; les contrôles TTY `e275ef81db` persistaient la référence
par le test. Leur rapprochement documentaire ne créait aucun reçu agent.

Cette fois le même double, sur un hôte jetable, crée son backend, lit les pièces,
écrit le graphe `tools/normalize.mmd` puis son rattachement/bindings dans le
manifeste via deux vrais `declare`. Il relit les deux via `read_declaration` :
octets identiques aux écritures. Reçus réels associés aux call_id dans `verdict.json` :
`public-capacity-7-0` / commit `633f11924f95bc40aa810b16ad004edbfe1804c9`,
`public-capacity-8-0` / commit `a92c31aac0d4d2593ccc8082b6862592c2728516`,
puis lectures `public-capacity-9-0` et `public-capacity-10-0`.

Après `step_done`, observation persistée `running=false`, `terminal_attested=true`.
Alors seulement le juge charge les trois lignes inédites de TTY et appelle
son exécuteur existant. L'inspection constate `DECLARED` sans ouvrir de base.
Le rejeu refuse avant ouverture/exécution :
`unsupported bundle: models/services/imports/hooks are not admitted by this pure executor`.

## Diagnostic précis et limites

Le message est générique : les clés effectivement hors allowlist sont
`declarations` et `vector_extension`, héritées du gabarit public créé.
Ce refus ne démontre ni présence d'un service modèle interdit ni défaut de la règle.
La politique `graph_runs` du backend autorise aussi des nœuds non purs : frontière
supplémentaire à étudier, pas un deuxième refus observé. Aucun champ supprimé,
aucune identité effacée, aucun manifeste réécrit côté juge pour passer le contrôle.

L'exécuteur TTY repris est identique octet pour octet jusqu'à ses tests annexes,
non importés. API `inspect_declared_entry` / `replay_rows` inchangée ; provenance
source TTY `4d808c499a`. Aucun nouveau runner. Le raccord de capacité d'un vrai
backend créé à cet exécuteur étroit reste à coordonner avec TTY ; Banc conserve
l'attribution et les reçus du parcours. Aucun correctif produit déduit de ce rouge.

**Écriture et relecture acquises sur cette exécution ; généralisation NON QUALIFIÉE.**
Les lignes inédites n'ont pas été exécutées et leur résultat métier n'est pas jugé.
Le succès `step_done` concerne seulement la persistance/relecture demandée au double,
pas le catalogue, le rejeu hors ligne ou une livraison réussie par DeepSeek.
Le TRANSFORM et les alias sont des décisions explicitement scriptées du plan
historique ; modèles lus dans la pièce par outil. Aucun attendu fourni à l'agent,
aucune règle conçue/corrigée par le juge. Aucun fournisseur ni paiement.

## Chemin utile comparé aux appels

16 appels réels : `list_files`, recherche de gabarits, quatre lectures de leurs
contrats, `create_backend`, lecture du manifeste, description du document,
échantillon brut, lecture de la pièce JSON, deux écritures, deux relectures,
`step_done`. Le même moteur de scénario que le rapport 06 est prolongé ; pas de
seconde fixture. Les cinq appels ajoutés sont la lecture du modèle et la paire
écriture/relecture pour graphe et rattachement. Les quatre lectures de contrats
couvrent deux candidats ; réduire cette découverte serait une variante à prouver,
pas une propriété autonome du modèle. Ni ingestion ni filtre/fiche ni recherche
naturelle ni délégation ne sont attribués à ce témoin ciblé.

## Preuves et reprise

Dossier privé PC :
`/home/lucied/.cache/rag3weaver-build/banc-persisted-normalization-20261204`.
`verdict.json` rapproche appels/réponses, fin attestée, SHA et refus ;
`persisted-entry-inspection.json`, `persisted-normalization-replay.json`,
`capacity-final-observation.json` et `tty-executor-provenance.json` gardent les bruts.
Common `validation-n0bq_nak` **ROUGE101, restes[], nettoyétrue**.
Le premier lancement sans WorkingDirectory explicite n'avait créé aucune validation
ni exécuté de test ; seule sa recette a été corrigée avant ce témoin unique.

Suite : qualifier, avec le propriétaire TTY et sans contourner ses garanties,
la capacité à rejouer les déclarations effectivement livrées. Ne pas relancer ce
même rouge. Les deux essais payants, leurs coûts, films et verdicts restent intacts.
Aucun dépôt, aucune hausse de plafond, aucun troisième essai payé.
