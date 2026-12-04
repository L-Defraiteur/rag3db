# Identité et fin corrélées, puis verdict absent après rechargement

## Passe exacte unique et arrêt

Source **7bf427369aee70bae62f12f301de08a59e623ca7**, branche `codex/ed-index-card-origin-04dec`, worktree PC `/home/lucied/git_workspaces/ed/04-12-2026-index-card-origin`.

**0/1/0, 28,90 s, rc101**, témoin exact `daemon_host::worktrees::index_card_identity_tests::the_index_card_keeps_the_actual_source_root_after_verdict_and_reload`. Nouveau rouge sur la relecture après rechargement. Arrêt sans correctif ni seconde passe. Les rouges antérieurs restent intacts.

Scope **validation-1ewybodk ROUGE101/restes[]/nettoyé**. Pas de modèle/fournisseur réel, repli global, observateur, F9, file ou déploiement. Même poste/confineur32G/j8, SDK2589 quatre pins conformes avant/après, modèle scripté et embarquement loopback synthétique.

## Seul oracle du titre corrigé

Produit et bundle byte inchangés depuis **ef8d8e1ebdc0218d0ced58ec1ba4f163b6f4cd38**, hôte0810 et ancêtres Recherche préservés, pas d'union99aed. Audit oracle-only-audit.json : seuls le nouveau témoin et les docs ont changé. Aucun calcul Git, suiveur ou backend modifié.

L'ancien contains sur le titre composite a été remplacé par un juge strict : lecture du vrai reçu ui, contrôle de sa racine et des valeurs fixture attendues label=code-rag3db-essai/branche=essai, puis sélection DOM de **la même carte** par repo et execution_id. Une seule carte correspond ; son premier champ d'en-tête doit être exactement `index code-rag3db-essai`, son champ `.index-git > .index-branch` exactement `branche observée : essai`. Aucun contains permissif ne remplace ces deux égalités.

Assertions de racine, prédicats et délais de fin/rechargement inchangés. Seules des sauvegardes de reçu/DOM par étape ont été ajoutées avant les assertions et après les étapes atteintes.

## Ce qui a réellement passé dans ce témoin rouge

La racine initiale visible passe. Le label complet et la branche complète de la carte correspondant au reçu passent. Le verdict final dans la page non rechargée passe : data-etat=fini et texte terminé, sans rechargement implicite de la page.

Identifiant exact conservé dans les deux DOM :

```text
index-cf9e6de148ab4a4ec85668f0bbc66d3f33651a2aaeb848bb64643f9668e7a673
```

Avant rechargement, stage-final.json montre la carte de backend60c98f501eb5, cette exécution, état fini et « terminé : 200 fichiers, 200 symboles ». Label, racine `/tmp/.tmpnfb5Wq/rag3db-essai` et branche observée essai restent présents. Ce sont des sous-assertions atteintes dans UNE fonction qui finit rouge, pas des tests autonomes verts.

## Premier nouveau rouge : relecture du verdict

La page a réellement été rechargée et son flux est ouvert. stage-reloaded-before-final-judge.json conserve le reçu chat relu et le DOM. La carte porte **le même execution_id**, le même backend, le même label, la même racine et la même branche. L'identité de lancement n'est donc pas perdue dans cette capture.

Mais le DOM indique maintenant **data-etat=en-attente**, barre0%, « état de cette exécution non disponible ; en attente du flux corrélé ». Le juge inchangé exige l'état fini avec le texte index prêt ; il échoue après20s de calme. Il ne s'agit pas seulement d'un changement de phrase : le statut corrélé fini lui-même n'est plus disponible à cette page.

Diagnostic borné : les cartes filtrent correctement le flux par execution_id ; les Map de lib/progres.ts sont en mémoire de page. Le rechargement les réinitialise. Le reçu index_origin conserve l'identité, pas un verdict final corrélé. Le Rag global de dépôt n'a volontairement pas été réintroduit pour remplir ce manque : il pourrait être celui d'une autre exécution. Le juge de racine placé après le juge final de réouverture n'est pas atteint ; sa présence au rechargement est observée dans le DOM sauvegardé, sans prétendre avoir exécuté cette assertion ultérieure.

Point de coordination à relayer à Archi/C7 : définir la source autorisée de réhydratation de l'état terminal pour cette même exécution (reçu/état hôte ou replay corrélé). Aucune de ces options n'est implémentée ici ; pas de nouveau cache opportuniste ni lecture d'un autre run. Ce constat ne remet pas en cause la persistance native de l'origine déjà qualifiée par Archi : origine et verdict sont distincts.

## Preuves exclusivement PC

`/home/lucied/.cache/rag3weaver-build/journaux-ed/index-card-origin-20261204-red-v2` :

- receipt-and-dom.json : première carte avant assertion de racine.
- stage-identity-before-assert.json : reçu et valeurs DOM exactes label/branche/repo/exécution.
- stage-before-final-judge.json puis stage-final.json : attente et fin effectivement atteinte.
- stage-reloaded-before-final-judge.json : reçu relu et DOM avant le juge qui échoue.
- observed-stages.json : recoupement des états fini/en-attente et de l'identité constante.
- test.log complet : refus, DOM/réseau du navigateur et résultat0/1/0 ; run.sh/source.sha/audit oracle-only, SDK/target, autorité/verdict.
- Film **2204918 octets** et fiche, suffixe7bf427369a, sous films/ ; aucune copie tablette/Git.
- Manifeste **23 fichiers / 2268052 octets**, réhash0écart, SHA256 **26fdbb2c7872942c12f1a2905960aa24760d5c580002b91193c32d0e2c0c1700**.

Aucun stage-reopened.json : le dernier juge n'a pas passé. Aucun vert global, F9, autre scénario Git/absence/collision ou multi-exécution revendiqué. Aucun changement après rouge, hormis ce compte rendu documentaire. Même ticket ouvert ; suite seulement après décision sur la restitution du verdict corrélé, sans relâcher le juge ni revenir au Rag global.
