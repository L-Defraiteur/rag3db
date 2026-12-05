# Découverte native d'une vue partagée : référence qualifiée et refus sans source

## Verdict borné

Source exacte exécutée `d8dacab0fe87bd4b228b2adbb8aeef8617c7d4f8`, produit
inchangé depuis `2f2c9c698b5d03bea1e5ff4f59d4247fbfedd39c` (diff des trois
blocs produit archivé vide). Correction du SEUL harnais après le rouge5f9a :
attente de fin des tours automatiques et corrélation des résultats au tour
courant. Une passe ciblée sous poste CPU/32G/j8, borne900s :
**1 vert / 0 rouge / 0 ignoré, 5,41 s**, rc0. Aucun autre test ni rejeu.

La garde de concurrence, le produit et les critères source/portée/active/WT
sont inchangés. Pour chaque décision de lecture, le harnais exige relance=true,
attend le message d'accord exact dans l'historique réel puis `run=null` (borne
30s par accord). Les deux captures sont conservées : respectivement un puis
deux messages utilisateur, run=null. Aucun tour synthétique n'est substitué
au produit, aucun sommeil arbitraire utilisé comme preuve de fin.

## Appel réel de B et contrôle discriminant

A est préparée par les primitives réelles, avec vue/HEAD fixture et attente
d'écriture réussis. L'attribution hôte lie la couche déjà accordée à son
manifeste depuis le reçu enregistré du propriétaire. La demande de B n'inclut
pas l'identité/path/layer A ; le modèle scripté utilise seulement le vrai
catalogue offert et appelle `views {}`. Résultat effectif : ok=true,
views=[backend, couche worktree A], active=backend/source task. Aucun autre
nom, fourche ou vue étrangère. Ensemble B inchangé ; listes Git worktrees
avant/après égales. Pas de worktree PR supplémentaire.

Ensuite, le discriminant supprime seulement le champ sources_de_vues d'une
sérialisation de la tâche pour simuler l'ancien registre. Il conserve les
mêmes vues/droits/active. Un NOUVEL appel réel B reçoit ok=false,
`views: assigned foreign layer has no verified source`. Pas de source devinée
sur la base du projet, du nom ou du chemin. Scope/active/WT toujours inchangés.

Les deux reçus retenus sont chacun associés à un appel assistant `views` par
`tool_call_id`, après le dernier message utilisateur du tour concerné.
L'historique précédent est conservé dans les bruts, mais ne peut pas servir
de résultat au discriminant. Un reçu actuel pour chaque appel, pas un ancien
succès choisi dans l'historique.

## Portée de la preuve et suite

Découverte native de la référence autorisée qualifiée sur cette fixture et
ce pin ; refus d'une attribution ancienne sans source qualifié. Ce n'est pas
un registre complet, ni une qualification de tous les callers/interfaces.
L'opération Rust hôte d'attribution doit être appelée explicitement par le
propriétaire ; les anciens callers ne deviennent pas qualifiés par magie.
La copie/réouverture de tâches et leurs données source compilent mais ne sont
pas testées par cette passe. Les vues locales sont préservées au mécanisme,
le retour positif inclut backend ; pas de qualification exhaustive des formes
historiques locales ni des cas source fermée/ambiguë par des juges séparés.

**Bloquant pour terminer le ticket global** : réutilisation de la vue pour
lecture/recherche de contenu et restriction explicite aux seules lignes
modifiées base/tête NON JOUÉES. La découverte et l'absence de nouveau worktree
ne prouvent pas ces deux maillons. Le marqueur hors diff reste l'oracle aval,
sans filtre post-top-k ni API inventée. Pas de nouveau run de ces maillons
sur cette reprise bornée. Aucun GO file/intégration/F9 déduit.

## Fermeture et conservation

Processus ciblé terminé rc0. Aucune des signatures FTS/Drop/relance sur
manifeste disparu des précédents rouges n'apparaît dans ce brut ; extraction
closing-errors.log vide. Cela ne qualifie pas la durabilité du moteur ni une
quiescence instrumentée. Tous les anciens journaux restent conservés.

Preuves PC :
`/home/lucied/.cache/rag3weaver-build/recherche/view-source-synchronized-20261205-17`.
17 fichiers, 406971920 octets, manifeste SHA256
`fab44255b8c0a5e7b943a999cffce1b43eeecb63392e583c3cb54823dde07c57`.
ELF copié SHA256
`6920df2bea82ac95e45df496596606f5d52c91c67ed41e40b10917fba43975d5`.
observed.json complet avec préparation, catalogue, tours, reçus et discriminant,
compile/source/commandes/test.log, ELF conservé. Ancien rouge16 intact.

## Reprendre / relais C7 et Archi

Même WT : `/home/lucied/git_workspaces/recherche/05-12-2026-pr-view-sharing`.
Branche `codex/recherche-view-source-05dec`, témoin
`daemon_host::shared_pr_view_tests::a_parent_agent_discovers_an_existing_authorized_pr_view_before_diff_search`.
Produit2f2, source de qualificationd8da ; pas de transfert de verts à une autre
composition. Pour C7→Archi : le raccord de source et sa façade ont franchi
l'appel positif et le refus sans source ; aucun diff produit actif à réserver
supplémentairement. Le ticket reste ouvert pour lecture/recherche et masque
diff, sous attribution explicite de la prochaine étape. Aucun fournisseur,
Sairen, service partagé, déploiement, file ou accès GitHub dans le parcours.
