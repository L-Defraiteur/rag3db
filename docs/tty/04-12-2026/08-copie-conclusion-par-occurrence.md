# Copie de conclusion TTY : présentation bornée par occurrence

## Réalisé

Sources17ecc4d8ad puis08f9eacc94, branche
codex/tty-repeated-conclusion-diagnostic-04dec, worktree luciepc
/home/lucied/git_workspaces/tty/21-11-2026-tty-card.
Seul rendu TTY vue.rs et témoins privés modifiés. Flux partagé, clôture, payloads,
trames et parseurs inchangés. Aucun Sairen, fournisseur ou déploiement.
Diagnostic/rouges originaux conservés : rapport07 et ticket orchestration existant.

La vue retient les identités des runs agents observés depuis la requête du tour.
Quand host_copy est présentée avant tout token, le run correspondant est marqué
comme déjà présenté. Ses tokens tardifs restent intégralement dans le transport et
ses reçus ; ils ne rouvrent pas une seconde réponse dans la vue.
La copie native n'a pas de champ run : association seulement si un unique run agent
est connu dans ce tour. Plusieurs candidats : aucune déduction, aucun token masqué
par cette association. Si un champ run explicite est présent mais étranger, il ne
peut pas être remplacé par le dernier run connu. Sans run observé, la copie reste
lisible comme auparavant ; ce correctif ne prétend pas résoudre une identité absente
ou ambiguë. Aucun rapprochement de phrases, contenus ou similarité ajouté.

Un ended.stopped explicite ferme la présentation des runs connus du tour : ni leurs
tokens tardifs ni une copie tardive n'ajoutent de conclusion après l'arrêt. Nouvelle
requête : nouvelle occurrence, nouveaux candidats ; les mots peuvent être identiques.
Les anciennes identités déjà présentées/arrêtées restent reconnues pour éviter leur
retour tardif dans le tour suivant. Les valeurs d'entrée restent intactes.

## Vérification ciblée sur17ecc4

conclusion_identity_preserves_equal_turns_and_stop_boundaries : **1/0/0**. Il inclut
le rouge synthétique original désormais vert dans les deux ordres, deux vraies
réponses de même texte dans deux tours/run distincts (deux occurrences visibles),
arrêt avant/après une copie, aucun nouveau texte de conclusion après l'arrêt, puis
nouvelle question permettant de nouveau une réponse même identique.

Vrai relais TCP/SSE réutilisant le reçu natif5dbfcc6 : **1/0/0,0,05s**, un affichage
dans l'ordre capturé ET dans l'ordre retardant les tokens.315trames de chaque côté,
comparaison payloads/ordre identique au diagnostic, un modèle et un step_done dans
la capture native. Ce test opt-in est exécuté explicitement (--ignored), pas sauté.
Les reçus verts sont dans identity-fix-relay/, séparés des anciens relay-*.json rouges.
Le transport natif n'a pas été modifié/rejoué ; le retard reste imposé par le relais
de test et n'est toujours pas attribué à la session historique de Lucie.

## Tête08f9 et premier nouveau rouge

La revue borne aussi le champ run explicite étranger (pas de fallback sur une autre
occurrence). Contrôles supplémentaires : plusieurs runs candidats et copie étrangère
ne cachent pas la réponse courante. Sur08f9eacc94, suite TTY lib sans le cas opt-in
nécessitant un reçu privé : **202verts/1échec/0ignoré**,1cas explicitement filtré.
Les contrôles conclusion/identités/arrêt et non-régressions host_copy/tokens passent.
Le relais TCP est qualifié sur17ecc4 et NON rejoué sur08f9 après le nouveau rouge ;
aucun vert global de cette tête ni F9 déduit.

Premier nouveau rouge : vue::tests::every_theme_colours_its_circle_cells,
vue.rs ligne2403. Thème ruche, couleur trouvée Rgb(52,49,77), attendue
Rgb(202,197,236). Diagnostic source discriminant sans rejeu : ruche.json utilise
le même glyphe ⬢ pour le cœur ET dans la liste des glyphes du cercle ; l'oracle
cherche la PREMIÈRE cellule par symbole et sélectionne le glyphe halo précédant
le cœur. Le halo #34314d correspond exactement à la couleur observée, le texte
#cac5ec à l'attendue. Le rôle sémantique n'est pas distingué par cet oracle.
Aucun diff theme.rs/anim.rs/ruche.json ni cette assertion dans le lot. Cela borne
un défaut d'identification du témoin ; aucun défaut produit de couleur ni causalité
du correctif de conclusion établi. Pas d'affirmation préexistant par un test de base
non exécuté. Ticket séparé créé pour ce défaut non corrigé.

Arrêt sans correction/rejeu après ce premier nouveau rouge, selon consigne.
Ticket couleur : docs/tty/tickets/2026-12-04-le-temoin-du-coeur-ruche-confond-les-glyphes.md.
Première action utile : reprendre ce diagnostic d'oracle, identifier la cellule par
rôle/position avec rouge avant correction, puis qualifier exactement la tête finale
et le relais, sans introduire de heuristique de texte. Pas de modification partagée
sans coordination Archi.

## Preuves et état

Preuves privées luciepc :
/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-conclusion-repetition/
identity-fix.{source,log,rc}, identity-relay.{source,log,rc}, identity-fix-relay/,
identity-final.{source,log,rc}, identity-final-diagnostic.json et identity-proof-sha256.txt.
Target propre : /home/lucied/.cache/rag3weaver-build/target-tty-conclusion-diagnostic-04dec.
Anciennes preuves et Cargo.lock docparsers privé préservés, aucune copie tablette.
Aucune commande de test laissée active. Aucun dépôt de lot/intégration revendiqué.
