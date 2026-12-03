# Tty, 3 décembre : expiration close, diagnostic de redémarrage qualifié

## Expiration : clôture terminée sur master

Sur demande de Lucie, contrôle des preuves avant clôture : lot
tty-question-expiry-lost en landed.tsv, tête auteur9a0ca0fd1aec282dcffa801a3a1e87f0d5c542ba,
commit atterri91c653ff2dbfdb42621cdc5e14b6eb18b4341c34, PR1205 MERGED,
mergeCommit0456add27875090cdade3bdd89c8d5600e872af0. Ces deux derniers commits
sont ancêtres d'origin/master après fetch. Pousseur : train rejoué VERT(rc0)
à01:08:27, poussé à01:09:30. Les preuves auteur rouge puis7+14verts et F8 sont
dans le rapport tty03 du2décembre ; aucune passe rejouée pour fermer une page.

Ticket déplacé et État corrigé dans le même commit dca41bbfb6a7eceffb4e5f5dc0605c0aa8040441,
branche tty-close-question-expiry, lot docs déposé. **Clôture elle-même atterrie** :
db7b691ee4468bb490eaa0fe889047de908f9893, PR1208 MERGED, ancêtre d'origin/master
vérifié. Chemin final :
`docs/tickets/closed/2026-12-02-une-question-expiree-sans-defaut-doit-etre-dite-perdue.md`.

## Point Qc suivant : diagnostic, pas restauration du run

Ticket de reprise durable, toujours OPEN :
`docs/tty/tickets/2026-12-02-reprendre-les-runs-a-questions-apres-redemarrage.md`.
Ticket du lot partiel, publié avant code/témoins :
`docs/tty/tickets/2026-12-03-une-attente-de-question-perdue-au-redemarrage-doit-etre-dite.md`.
Ils sont dans la branche du lot en attente d'atterrissage.

La continuation d'un appel à questions est une file mpsc en mémoire. Le journal
existant conserve les runs terminés, pas une continuation exécutable. Aucun
second stockage ni faux mécanisme de reprise n'a été ajouté. Après redémarrage,
une attente absente de cet hôte est refusée avec **error_kind=lost, resumed=false**.
Le message conserve les autres raisons possibles (réponse déjà donnée, délai
passé ou attente inconnue) : pas d'historique durable inventé.

Autre défaut réellement reproduit : les deux processus émettaient #q@1. La
poignée publique est désormais propre à l'appel, distincte du compteur interne
de la question ; le registre continue à vérifier son jeton propre. Réutilisation
du générateur aléatoire existant, avant lancement du graphe ; aucun jeton réel
d'authentification lu, modifié ou renouvelé. Le client traite la poignée comme
opaque. La table d'attentes conserve la correspondance avec l'identité interne.

**Réalisé et qualifié ici** : diagnostic via `/questions/answer` d'un `/call`
dont l'attente n'est plus résoluble ; une ancienne réponse ne ferme pas une
nouvelle question ; la nouvelle reste répondable par sa propre poignée.
**Non réalisé** : restaurer la continuation, rejouer un run depuis son journal,
réconcilier durablement questions répondues/expirées/perdues, ou reprendre une
tâche humaine persistée. BusQuestionBox et « Depuis ta dernière visite » sont
d'autres consommateurs ; leur reprise n'est pas déclarée livrée par ces verts.

## Deux vrais processus sur les mêmes données jetables

Témoins prépubliés4539e9e877 puis sélection des enfants renforcée, avant tout CPU,
sur **b2ed5c5986fceced085b44ea5816db214f23e1dc**. Aucun hôte de Lucie utilisé.
Pour chaque scénario, un enfant démarre le vrai hôte, pose sa question, écrit
sa poignée et termine son propre processus (exit0) pendant l'attente. Le parent
l'attend ; un second processus rouvre le même backend et ses mêmes répertoires,
avec une session neuve. Ce scénario est une perte de processus, pas une preuve
de coupure électrique ou de tous les modes d'arrêt.

Les enfants sélectionnent le test nommé, jamais zéro test accepté. L'enfant
avant est une préparation volontairement interrompue, pas un « test vert »
compté à part ; l'enfant après doit avoir exécuté ses assertions et conclu1/0/0.
Le parent vérifie le marqueur de question réellement émise. Pas de registre ou
de continuation conservé entre processus, ni simulateur qui fabriquerait le statut.

Rouge observé : **0PASS/2FAIL/0ignored**,0,79s. Causes exactes dans les enfants :
error_kind null au lieu de lost ; ancienne et nouvelle poignée égales à #q@1.
Raw conservé avant correction, pas de rouge de fixture/import/compilation.
Correctif33de6e33de1f1f5c54a379d23b9b460239e6d9ba, puis précision du périmètre :
tête finale propre **35647c87d53b674936b12d3eccfa4bb234383640**, branche
**cx-tty-question-restart-status**. Témoins BYTEinchangés depuis b2ed.

| Qualification sur cette tête | Résultat lu |
|---|---|
| redémarrages réels |2PASS/0FAIL/0ignored,0,80s |
| appels à questions existants |4PASS/0FAIL/0ignored,0,90s |
| AskNode, dont l'expiration atterrie |7PASS/0FAIL/0ignored,2,06s |
| boîte de question de tâche, régression existante |1PASS/0FAIL/0ignored,1,01s |
| check_features, tête propre |CHECK_FEATURES VERT9/9 |

La régression de boîte de tâche vérifie le parcours existant sans redémarrage ;
elle ne qualifie pas sa reprise durable. Aucune passe complète d'auteur : le
pousseur la joue sur master. Aucune suite supplémentaire imposée par les chemins
de ce lot dans required_suites.txt. Rien de sauté annoncé vert.

## Preuves conservées à luciepc

Sous `~/.cache/rag3weaver-build/journaux-tty/` :

- `2026-12-03-question-restart-red-b2ed/`, source/lib/rc, witness.log, copie
  e2e-full.log et charge.tsv avant fix ; SHA witness.log
  c2fc0c38c72f1bcb38864db8ebd8181737a8d1ab78e48d91bd18fcad85ed54e3 ;
- `2026-12-03-question-restart-green-35647/`, source/lib, restart/calls/asks/task
  et leurs rc, attest.log et un journal par jeu de features.

SHA des logs verts (restart, calls, asks, task, attest) :

```
95593cf3b7054cb6349892a35931348c5ed33a997c23797dc5bd7de0f0d55ea3
945c1760df239dd9fed45cd58a7a01186a17f9deeb59235ea4bd32f59856073b
0b8b645803dd7843ecf704dbb16cca9569a2557eec26bd13f728a9054eb52e10
a1a3bcbcaf8415aad6b1a5af502452ba7a85834fc4d1197d141c03724477cbae
f1d9385cd052f2b2a4f242abdcb98c5bf770097c0ddd8d4a8af3239902a2183b
```

Portées sous validations/ : rouge validation-tcby_lkm ; verts
validation-m3v9dz44/restart, validation-vqhtw7d2/calls,
validation-kolv4rdw/asks, validation-k21mcu_7/task.
Poste cpu/32G, CARGO_BUILD_JOBS=8 ; rouge timeout30m/KILL30s, groupe vert70m/KILL30s.
Lib épinglée identique :
`rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.
Les refus des scénarios négatifs de garde font partie de leur test, dont le
verdict est VERT ; l'attestation finale est réellement9/9, pas une garde8/8 adaptée.

## Dépôt et Reprendre

**Dépôt accepté tty-question-restart-status**,13lots en file au dépôt,
branchecx-tty-question-restart-status, tête35647c87d53b674936b12d3eccfa4bb234383640,
kindrust, témoin a_restarted_host_reports_a_lost_question_without_resuming_it,
suite lib, extra=-, parent=-. Accepté ne signifie pas atterri : pas de PR fusionnée
revendiquée pour ce nouveau lot. Ticket de diagnostic en cours jusqu'au verdict
du pousseur ; celui de reprise durable reste ouvert même après cet atterrissage.

**A2 intact** : ligne created-backend-param-2 toujours en file,
branchecx-created-backend-param-2/SHA3c8639b42591142d32fd775dc8047f8ef609e5d4,
parented-create-backend-files-2 inchangés ; SHA distant relu. Pas de redépôt,
repose, test ou édition de ses sources dans ce travail.

Worktree d'écriture : `~/git_workspaces/tty/20-11-2026-index-pas-pret` ; celui des
passes : `~/git_workspaces/tty/21-11-2026-tty-card`, détaché et propre sur35647,
target tty existant `~/.cache/rag3weaver-build/target-cx-tty-wt/21-11-2026-tty-card-crate`.
Les validations sont terminées rc0, pas de processus de test ou service persistant
laissé actif. Hôtes réouverts fermés explicitement, enfants récoltés par leur parent,
temporaire du témoin possédé par celui-ci. Pas de nettoyage des worktrees/targets
ou archives. Le rapport est poussé et déposé en docs séparées pour garder le SHA
de code et son attestation figés.

À suivre : queue/log/landed du nouveau lot ; lire et conserver tout rouge avant
rejeu, vérifier PR fusionnée et ancêtre de master, puis fermer son seul ticket.
La reprise durable et la vue des questions humaines restent les points Qc suivants,
avec leur périmètre propre ; les opérations réservées à Lucie restent en attente.
