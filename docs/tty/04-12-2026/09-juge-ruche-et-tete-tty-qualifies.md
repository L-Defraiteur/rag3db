# Juge ruche corrigé, tête TTY et relais qualifiés

## Source et résultat

Source exacte 580b30c958b88ba52343ecf298a6d12856decbaf, branche codex/tty-repeated-conclusion-diagnostic-04dec,
worktree luciepc /home/lucied/git_workspaces/tty/21-11-2026-tty-card.
Reprise de df7282d50a et du rouge archivé08f9 :202verts/1échec. Aucun rejeu Sairen,
fournisseur, modification de flux/clôture partagés ou déploiement.

La confusion est confirmée dans le buffer réel du thème ruche, ligne1 :
⬢ halo colonne3, Rgb(52,49,77) = #34314d ; ⬢ cœur colonne6,
Rgb(202,197,236) = #cac5ec. Le juge ancien cherchait la première cellule portant
le symbole, donc celle du halo. Le rôle cœur est déclaré à une autre position
par le gabarit d'animation. Pas de défaut produit couleur établi.

Seul le juge every_theme_colours_its_circle_cells est corrigé : position des rôles
déduite du gabarit déclaré à image0, substitution des glyphes gauches et adaptations
existantes, largeur de colonnes du terminal. Assertion d'une ligne unique et des
symboles aux positions distinctes, puis couleur attendue et gras vérifiés comme
avant. La sélection n'utilise ni couleur ni gras pour trouver la cellule dont elle
juge ces attributs. Aucune couleur attendue, palette, animation ou rendu produit
modifié dans cette reprise. Les6thèmes passent le ciblé **1/0/0**, rc0.

Sur cette MÊME source :
- suite TTY lib **203/0/0**,1,01s, rc0 ; un seul cas opt-in privé explicitement filtré ;
- ce cas de relais, joué ensuite explicitement (--ignored), **1/0/0**,0,06s, rc0,
  aucun ignoré dans le bilan demandé :315trames dans chacun des deux ordres,
  un affichage de conclusion dans l'ordre natif capturé et l'ordre retardé contrôlé.

Les contrôles identités/tours identiques/arrêt sont inclus dans la suite lib.
Les anciens rouges restent conservés ; la tête n'est plus bloquée par l'oracle du
cœur. Pas de nouveau rouge ni de relance supplémentaire après ces résultats.
Le transport natif source5dbfcc6 est la capture précédente, non régénéré : seul son
rejeu de rendu est joué sur la tête corrigée. Le retard demeure un ordre de test,
non une observation prouvée du flux natif de Lucie. Aucun F9/backend global,
intégration ou correction de son historique personnel déduit de ces verts.

## Preuves et reprise

Preuves privées PC :
/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-conclusion-repetition/
ruche-role.{source,log,rc}, ruche-role-observed.json,
qualified-tty.{source,log,rc}, qualified-relay.{source,log,rc},
qualified-head-relay/relay-{natural,delayed}.json et qualified-proof-sha256.txt.
SHA de l'index : 0ea59038a8c5f84dea84aba9084fa9e6c157b85e3033044aa64b47a99ec7802c.
Cargo.lock privé docparsers conservé à son chemin initial, empreintes avant/après
strictement identiques dans ruche-private-lock-{before,after}.sha256. Aucun ajout
Git de lock privé, vidéo, target ou preuve ; aucun transfert tablette/suppression.
Target propre /home/lucied/.cache/rag3weaver-build/target-tty-conclusion-diagnostic-04dec.
Aucun test laissé actif. Source publiée, qualification locale ne vaut pas landed.

Tickets du thème et de conclusion actualisés, intégration non vérifiée ; limites
sans identité de run dans une copie ambiguë du rapport08 inchangées. Prochaine
étape : composition/intégration selon orchestration, sans rejouer Sairen ni changer
les flux partagés hors coordination Archi.
