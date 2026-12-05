# Un échec définitif communiqué relance encore des pas

- **État** : ouvert (5 décembre 2026, écrit par tty)
- **Pour** : tty, avec archi pour la boucle de l'équipier ; décision de conception à prendre (voir plus bas)
- **Famille** : produit
- **Gravité** : moyenne. Une tâche dont la dépendance externe a refusé définitivement, et qui l'a dit à la personne, rejoue
  ses pas et répète sa conclusion : du temps et des appels au modèle pour rien, et un fil qui se répète.
- **Atteignable en service** : oui, dès qu'une commande ou un service tiers refuse sans suite possible pendant une tâche
- **Touche rag3weaver** : oui (la boucle des pas de l'équipier, `remaining` et la fin d'une tâche)

## Ce que c'est

Le témoin `daemon_host::teammate_tests::definitive_external_failure::a_single_definitive_external_failure_does_not_repeat_its_conclusion`
(écrit le 5 décembre, commit `78d8b2e695`, rapport `docs/tty/05-12-2026/01-echec-definitif-et-relances-de-pas.md`) joue
une tâche dont la commande échoue définitivement (`exit 73`, « dépendance externe définitive ») ; le faux modèle le dit à
la personne et conclut sans relancer. L'hôte joue pourtant **trois** pas au lieu d'**un** : tant que `remaining` n'est
pas vide, la boucle relance un pas. Le rouge est conservé sur la branche `codex/tty-empty-remaining-control-05dec`
(tête `d6473a2b74`) ; il est sorti du lot `tty-empty-remaining-control-2`, qui porte le reste (conclusion répétée, contrôle
« remaining vide » vert, diagnostic SSH).

Le contrôle voisin `definitive_external_failure_empty_remaining` (même échec, `remaining` vide) est vert : avec rien à
faire, la tâche s'arrête bien. L'écart tient donc à ce que la boucle fait d'un `remaining` non vide après un échec dit
définitif.

## La question de conception

1. **Comment un agent déclare-t-il un échec « définitif » ?** Un champ de `step_done` (`blocked: "definitive"`, une
   raison), une sorte de ligne de la boîte, ou la déduction par l'hôte d'un code de sortie et d'un message — ce dernier
   serait fragile et inventerait un verdict.
2. **Que devient `remaining` ?** Vidé par l'hôte quand l'échec est définitif ; gardé pour mémoire mais ignoré par la
   boucle ; ou transformé en question à la personne (« la suite n'est pas faisable : que veux-tu ? »), qui suspend la
   tâche sans la relancer.
3. **Qui peut lever le blocage ?** Une réponse de la personne relance-t-elle la tâche, et sur quel `remaining` ?

## Ce qu'il faut

Une décision sur 1 à 3 (Lucie ou ca), puis un lot : ce témoin comme rouge, rejoué tel quel, puis vert ; le contrôle
« remaining vide » toujours vert ; aucune réponse du modèle ni résultat d'outil fabriqué par le juge.

## Critères de fin

Le témoin vert sur la branche du correctif, déposé avec lui.
