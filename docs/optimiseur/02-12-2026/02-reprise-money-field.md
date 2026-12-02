# Reprise Codex — money-field

## Lecture et dépendances

Passation origin/master `docs/orchestration/02-12-2026/03-passation-a-codex.md`
et rapport `01-rapport-de-la-session.md`, sections « Reprendre » et « Ce qui
n'est pas commencé », lus le 2 décembre. Money-core est intégré par PR 1159,
commit landed a021b3b0a0d39674aba845ccb9e466327bb3666e, ancêtre du master lu
5985fe9e577cdfab56912eeca3bb048629c84c37. Premier lot disponible : money-field.
Ticket de reprise : `../tickets/2026-12-02-money-field.md` (aucun ticket de ce nom trouvé
dans les docs master ; les issues GitHub du dépôt sont désactivées).

Queue/log/landed et inbox G consultés sur luciepc. Check-features-nect4r,
source c53230aaa3, repris dans le train 20261202-202114-013 après un rouge
instable de daemon_host worktrees, passé vert trois fois isolément selon le
log du pousseur. Aucune intervention sur ce train, aucun rejeu demandé.
Dernier état consulté vers 20:31, heure PC : pas encore de landed de ce lot.
605 Gio libres lors du contrôle initial ; les lots présents sont préservés.

## Travail publié

Branche `money-field`, worktree local et PC :
`~/git_workspaces/G/02-12-2026-money-field`.

- 25b85494ca : ticket et témoin d'aller-retour exact natif et somme par devise.
- 1f82dcd478af8d59d713788e44058452e43dbff0 : déclaration explicite du test Cargo
  (autotests=false), témoins des déclarations et des valeurs invalides.

Aucun changement produit. Le premier lancement a été retiré de la file poste
avant exécution pour corriger l'enregistrement du test ; pas de rouge produit
inventé. Nouvelle commande en attente poste CPU, PID 3559521 observé à 20:31,
dix demandes précédentes. Timeout de la commande après admission : 50 minutes,
mémoire 32G, jobs 8. Journal :
`~/.cache/rag3weaver-build/money-field-20261202/red-1f82dcd478.log`.

Target neuf : `~/.cache/rag3weaver-build/target-G/money-field-20261202`.
Target conseillé ods-writer conservé sans modification : non vide sans
`.arbre-du-target`, donc non réutilisable par la garde actuelle.

## Reprendre

1. Lire le résultat du journal rouge ci-dessus et contrôler la fin du processus
   avant toute relance. À cet instant il ne contient que le SHA : test pas joué.
2. Diagnostiquer tout échec de harnais/compilation ; seul un échec du témoin
   observé autorise le correctif produit. Aucun verdict vert n'est acquis.
3. Implémenter le contrat du ticket : type sémantique Money, Struct exact,
   devise de champ et exposant ISO par défaut, normalisation et JSON Schema.
   Préserver les contrôles d'évolution ; pas de conversion implicite d'échelle.
4. Témoins verts, suites courtes requises puis check_features exact-head propre,
   et dépôt au pousseur. Les lecteurs et conversions sont les lots suivants.

Les bases, services, retours 72h et nettoyages réservés à Lucie n'ont pas été
touchés. La reprise de novembre ne vaut aucune réactivation de ces opérations.

## Suite après le rouge confirmé

Les trois échecs du journal red-1f82dcd478 sont dus à `unknown variant money`
à la désérialisation. Correctif c2eb9aff80 : 4 verts/2 rouges de fixtures,
diagnostiquées puis corrigées sans changer les règles du catalogue. Tête
208eeb0b4e (master fusionné, check-features-nect4r intégré PR 1169) : les six
témoins Money sont verts, 0 échec/0 ignoré, journal
`money-field-20261202/green-208eeb0b4e.log` sur luciepc.

Le lot conserve les métadonnées des deux configurations, résout l'exposant
ISO depuis Money et stocke uniquement l'entier mineur et la devise. Validation
avant ingestion/création/mise à jour et lien ; le changement de devise/scale
est refusé sans conversion implicite. La réinscription des propriétés de
relation a reçu le même refus (7f377fb78d), avec extension du témoin catalogue.
JSON Schema `object`/`format: money` est pris en charge sur un champ d'entité.
Le README et les nouveautés décrivent le contrat et ses limites.

Qualification en cours : suites courtes Money/JSON Schema/config/évolution,
puis e2e_code_sync imposée par les chemins catalogue/code. Attestation des
neuf jeux de features et dépôt pousseur encore à acquérir. Aucune opération
sur les services ou bases de Lucie.
