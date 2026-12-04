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

## Suite native : génération, clôture, transport et rendu liés

Sources :5dbfcc6b3b (témoin hôte/SSE) et755ef61ac3 (rendu par relais TCP local),
même branche codex/tty-repeated-conclusion-diagnostic-04dec/worktree PC. Le cas
synthétique67b4 reste conservé. Aucune modification du flux partagé ou de la clôture,
aucun parseur ni fournisseur. Seulement modules privés de tests et déclarations.

### Transport natif réellement observé

Nouveau témoin lib one_conclusion_keeps_its_model_calls_closure_and_real_sse_trace :
vrai DaemonHost isolé, dépôt jetable, HTTP /ide/teammate/mailbox et client SSE réel
rag3weaver_tty::flux::suivre, écoute127.0.0.1:port éphémère. Le modèle seul est doublé,
une génération donnant un texte unique de304fragments et un appel step_done.
Sink natif instrumenté avant transmission, demandes/options modèle, appels/résultats
outil, boîte et enveloppes SSE conservés. Résultat **1/0/0, 2,71s**, rc0,
validation-2lako_vj VERT. Un appel modèle, un step_done commencé/terminé, une copie
host_copy, une fin utile "fait sans plan",315trames reçues. Le texte des Token reçus
est exactement celui émis par le modèle, sans perte ni doublon.

L'ordre NATIF de cette passe contient d'abord les tokens (premier au rang2), puis
host_copy (rang312). Il NE reproduit PAS une copie avant tous les tokens.
Cette observation ne prouve pas qu'un autre ordonnancement natif serait impossible.
Aucun historique personnel ou Sairen consulté/instrumenté, aucune attribution de la
reformulation ou troisième conclusion rapportée par Lucie à ce mécanisme précis.

### Même contenu natif, vrai transport local, ordre contrôlé discriminant

Le second témoin TTY lit le reçu natif privé puis sert ses enveloppes inchangées via
un relais HTTP/SSE TCP local de test, reçu par le vrai flux::suivre puis Vue::trame.
Chaque payload reçu est comparé à celui annoncé par le relais : aucune trame perdue,
ajoutée ou modifiée. Les nouveaux ids SSE du relais sont monotones ; les ids et
rangs du serveur natif restent conservés dans le reçu et la correspondance d'ordre.
L'identité du relais n'est pas celle du serveur natif et n'est pas prétendue telle.

Sous-cas1 : ordre effectivement capturé,315trames, une conclusion visible.
Sous-cas2 : mêmes315trames ; le relais de TEST retient explicitement tous les Token
jusqu'après host_copy. Ce n'est PAS un ordre naturellement observé. Cet ordre impose
le seul facteur changé ; tokens, texte natif, appels modèle et clôture restent les
mêmes. Résultat : **deux occurrences visibles** pour un unique texte émis — copie
historique et texte reçu ensuite. Historique ET zone vivante suivis après chaque
trame ; snapshots, payloads, correspondance d'ordre et résultats conservés.

Témoin native_conclusion_over_local_transport_is_visible_once : **0/1/0, 0,06s**,
rc101. Il est opt-in car il requiert le reçu natif privé ; exécuté expressément avec
--ignored, aucun ignoré dans le bilan demandé. Ce n'est pas un test sauté présenté
vert. Premier nouveau rouge conservé, arrêt sans correction ni relance supplémentaire.

Conclusion bornée : une seule génération/clôture peut donner deux affichages quand
cet ordre est imposé via un vrai transport local et des trames issues du vrai hôte.
La capacité du transport natif non modifié à produire cet ordre précis reste NON
ÉTABLIE par cette passe. Ne pas remplacer cette limite par un diagnostic de la
session historique. Une déduplication par similarité n'a été ni ajoutée ni proposée.

### Preuves et reprise

Répertoire PC inchangé :
/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-conclusion-repetition/
native-transport.{source,log,rc}, native-transport-full.log,
native-transport-observed.json ; relay-render.{source,log,rc} ;
relay-natural.json et relay-delayed.json (reçus/snapshots/ordres) ;
native-relay-diagnostic.json et index SHA actualisé proof-sha256.txt.
Targets PC propres cités plus haut ; aucun transfert tablette. Pas de test encore
actif après ces passes. Les contrôles nouvelle utile/question suivante/arrêt restent
ouverts, sans vert déduit. Avant tout correctif partagé, coordonner Archi ; première
suite utile : prouver/borner l'ordre atteignable du multiplexeur natif puis décider
le contrat d'identité/occurrence de copie et de texte, sans changer ce contrat ici.
