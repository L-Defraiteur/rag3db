# Reprise Codex — money-field

## Lecture et dépendances

Passation origin/master `docs/orchestration/02-12-2026/03-passation-a-codex.md`
et rapport `01-rapport-de-la-session.md`, sections « Reprendre » et « Ce qui
n'est pas commencé », lus le 2 décembre. Money-core est intégré par PR 1159,
commit landed a021b3b0a0d39674aba845ccb9e466327bb3666e, ancêtre du master lu
5985fe9e577cdfab56912eeca3bb048629c84c37. Premier lot disponible : money-field.
Ticket de reprise : `tickets/money-field.md` (aucun ticket de ce nom trouvé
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
