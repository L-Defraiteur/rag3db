# Règle persistée du double et trois lignes inédites : rapprochement vert

## Verdict exact

**Persistance/relecture : VERT pour le double scripté. Généralisation sur les trois
lignes inédites : VERT pour cette règle scriptée. Catalogue complet et DeepSeek :
NON QUALIFIÉS par cette preuve.** Aucun parcours agent ni runner rejoué ; analyse
JSON hors ligne uniquement, rc0. Aucun fournisseur, paiement, build ou dépôt.

Le rapport 07, son 0/1/0 et son refus TTY initial restent intacts. Les 16 fichiers
de son manifeste ont été revérifiés taille/SHA, ainsi que le manifeste lui-même.
Le nouveau résultat joint deux exécutions déjà conservées : écriture/relecture
agent `2a2f60e5e5`, puis rejeu natif TTY compatible `e43487cf4ee12dd2d01df6782355a24df04a9d92`.
Ce n'est pas un nouveau parcours IDE entièrement rejoué et devenu vert.

## Identités, arrêt et résultat

55 contrôles de provenance/intégrité sont vrais. Les réponses aux deux `declare`
et deux `read_declaration` sont rapprochées par vrais call_id, même backend créé
`public-format-probe`, même chemin et mêmes octets. Les SHA concordent avec la
copie source TTY, ses corps lus et ses SHA avant/après de source/copie :

- graphe `03849f80a93c070543d8e04e0d15f22d74178ba1f06d0f4cadd20ab244792f12` ;
- manifeste `bf6e7e99df727026d4ec16538b3f674f7235d911e591947c58cf2ed090a3c5a4`.

Observation persistée originale : `running=false`, `terminal_attested=true`.
Provenance TTY reliée au SHA du verdict original, sans nouveau lancement agent.
Le rejeu conservé appelle le graphe nommé `normalize`, `dry_run=false`, sur copie
isolée ; seuls les enregistrements `rows` sont fournis, jamais règle/alias/taux.
Run natif réel `graph-1a23ef1d451-4`. Aucun faux tool_call_id agent n'est créé pour
ce run : il reste un identifiant de run natif, avec origin `native_executor_control`.

Le comparateur existant `concession_normalization.compare_heldout`, après extraction
par `concession_oracle.records`, compare la réponse native aux attendus indépendants
du reçu documentaire TTY précédent. Identité des trois lignes vérifiée contre ce
reçu et le fichier heldout ; SHA compact du payload vérifié. Références exactes,
sans doublon, puis prix/statut/énergie :

| Référence inédite | Prix TTC observé | Statut | Énergie |
|---|---:|---|---|
| UNSEEN-DOC-HT | 14814 | connu | GAZOLE |
| UNSEEN-DOC-TTC | 23456 | connu | GAZOLE |
| UNSEEN-DOC-UNKNOWN | absent | sur demande | GAZOLE |

Le comparateur accepte absent/null pour le prix inconnu, jamais zéro à sa place.
Les quatre contrôles métier (ensemble des références + trois lignes) passent.
L'attendu n'a pas servi d'entrée agent ni de règle ; aucune réparation métier.

## Modèles, réserves et bornes

Reçu natif : `new_model_generations=0`, `models.calls=0`, tous tokens à zéro.
Les types actifs sont ValueNode/RhaiNode/RhaiNode. Source du runner compatible
relue : services/imports refusés, copie exacte, base en mémoire relocalisée,
sans réactions et `open(..., None)`. Aucun MeteredLlm/Ledger n'est installé par
ce chemin pur : il n'emprunte pas la réservation d'un appel modèle. Le reçu n'a
pas de compteur autonome des réserves ; aucun inventaire global du Ledger ni
solde de campagne nouveau n'est prétendu. L'analyse de rapprochement n'appelle
elle-même ni runtime ni modèle et ne peut créer de réservation.

La référence de normalisation et les alias restent des décisions scriptées
historiques. Trois cas réussis ne démontrent pas toutes les entrées possibles,
ni la découverte/conception autonome de ces règles par DeepSeek. Délégation,
recherche naturelle, filtre/fiche et site visiteur restent des verdicts distincts.
Les appels utiles restent les 16 du rapport 07 ; aucun appel supplémentaire agent.

## Preuves et reprise

Dossier du rapprochement PC :
`/home/lucied/.cache/rag3weaver-build/banc-normalization-joined-20261204` :
`verdict.json`, `reconcile.py`, `reconcile.log`, `rc`, `proof-manifest.json`.
Le script réemploie le comparateur existant ; il n'exécute pas de normaliseur.
Il ne transforme pas le runID natif en reçu d'outil agent pour faire entrer les
pièces de force dans l'enveloppe CLI historique du juge.

Reçu TTY :
`/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-03-concession/delivered-compatibility-20261204/native-replay.receipt.json`,
SHA `86b3b19d17260918fefd61b1b2a54ed58bc240ea8f87b951d5f73778af070b70`.
Index TTY neuf fichiers vérifié :
`8cb76e6d693fbbf2b0eef55c76ea8c307c3b2714e9079510c1bf239c5ac10891`.
Rapport TTY `docs/tty/04-12-2026/01-compatibilite-du-rejeu-isole.md`,
HEAD distant documentaire vérifié `1092ad4bba3f779b763ec3216b6226b991e42d22`,
source qualifiée e43487 ancêtre de ce HEAD. Aucun delta runtime importé dans Banc.

Le maillon ciblé persistance → relecture → arrêt → généralisation trois lignes
est désormais documenté par rapprochement. Le ticket parent reste ouvert pour
le résultat concession réel. Films, essais payants et rouge historique conservés.
