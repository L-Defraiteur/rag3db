# Répétition de conclusion TTY : premier diagnostic discriminant

## Source et cadre

Branche isolée codex/tty-repeated-conclusion-diagnostic-04dec, worktree luciepc
/home/lucied/git_workspaces/tty/21-11-2026-tty-card. Base96c99cb8c52ea926b1159a9a80923d6eb2a95b81.
Ticket repris exactement depuis db9bcdeccb (branche codex/search-code-require-index-04dec) :
docs/orchestration/tickets/2026-12-04-la-conclusion-du-tour-se-repete-dans-le-tty.md.
Aucun accès Sairen/tablette/provider ni déploiement. Aucun diff runtime/parseur.

## Témoin natif existant recoupé

image_pdf_double_finishes_with_an_answer_and_one_accepted_step_done : **1/0/0,
2,40s**, rc0, validation-8nmq1lpe VERT sur base96c99. Vrai hôte/outils, modèle doublé,
refus PDF inchangé, fin "fait sans plan", un seul step_done. Les demandes au modèle,
propositions et retours outil sont dans existing-observed.json et le journal complet.
Cela ne prouve pas l'absence de répétition pour toute génération ni le rendu TTY ;
les tokens/rendu n'étaient pas instrumentés par ce témoin.

## Discrimination du rendu, premier rouge

Nouveau test privé tty/src/vue/repeated_conclusion_tests.rs. Aucun correctif produit :
seule déclaration de module dans vue.rs, sous cfg(test). Le producteur local scripté
est appelé une fois et retourne une unique conclusion marquée742. Trames/boîte de
fixture explicitement synthétiques, pas trace d'une session personnelle ni test
end-to-end du transport réel. Un Token, un RunFinished, une copie origin:host_copy.
Le test varie seulement leur ordre de livraison entre sujets.

Premier oracle889aa32a8b : 1/0/0, mais ne comptait que l'historique validé. Revue :
il omettait la zone vivante. Ce vert n'établissait donc pas l'unicité de l'affichage.
Oracle renforcé67b4b778ed : compter historique ET en_cours avant ended, sans comparer
par similarité ni dédupliquer le texte. **0/1/0, rc101**, arrêt au premier rouge.
Sous-cas tokens avant copie : une conclusion. Sous-cas copie avant token : deux
occurrences, une dans l'historique et une dans la zone vivante. Compteurs identiques :
une production scriptée, un événement Token, une fin de run. Ce rouge suffit donc à
produire un double affichage sans régénération ni relance de pas dans cette fixture.
Pas de seconde invocation du producteur, pas de sortie modèle inventée après arrêt.

Mécanisme source : mailbox_line masque origin:host_copy si streamed_this_turn est
vrai. Si la copie arrive avant tout token, elle est validée dans l'historique ; le
token reçu ensuite remplit en_cours. La copie a déjà clos/remis à zéro le timer
close_pending : la prise des seules lignes validées ne révèle pas ce second texte
encore visible. Le test ne modifie aucun de ces comportements.
Le commentaire de late_tokens_tests.rs documente déjà des tokens pouvant arriver
après RunFinished, sujets relayés par des threads différents. L'ordre testé est
une hypothèse de transport à vérifier sur traces effectives, pas une preuve que cet
ordre s'est produit chez Lucie. Sa reformulation et sa troisième réponse peuvent
encore relever d'une génération/relance distincte ; aucune attribution fine établie.

## Arrêt, limites et reprise

Arrêt sans correctif ni nouveau test après ce premier rouge. Contrôles utiles note
intermédiaire/nouvelle question/arrêt sans nouveau texte encore NON JOUÉS ; ne pas
les déclarer verts. Prochaine action : raccorder dans un témoin natif la trace des
appels modèle, résultats step_done, tokens et ordre inter-sujets au rendu, puis
vérifier si cet ordre est effectivement atteignable. Coordonner Archi avant tout
changement partagé de clôture/flux. Pas de masquage par ressemblance de phrases.

Preuves privées PC :
/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-conclusion-repetition/
existing.{source,log,rc}, existing-full.log, existing-observed.json ;
render.{source,log,rc} (oracle historique seul), render-visible.{source,log,rc},
render-visible-observed.json (oracle visible rouge) ; proof-sha256.txt.
Target TTY propre : /home/lucied/.cache/rag3weaver-build/target-tty-conclusion-diagnostic-04dec.
Deux essais de rendu par cargo test --offline sous poste cpu ; pas de fournisseur.
Aucune commande de test laissée active, preuves antérieures et Cargo.lock privés
préservés ; aucun fichier personnel supprimé.
