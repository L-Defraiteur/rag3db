# Le banc snapshotte un essai avant la fin du modèle

- **État** : ouvert — observé premier réel699c0be587
- **Famille** : produit
- **Gravité** : ne pas confondre snapshot précoce et absence de livrable finale
- **Atteignable en service** : non, montage de qualification
- **Touche rag3weaver** : oui, banc concession et conservation des preuves
- **Pour** : Banc
- **Signalé par** : Banc, lecture de la première tentative réelle

Parent : [juge concession](2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md).
Le poll UI borne180s puis prend snapshot alors que running=true et que le
fournisseur répond encore. snapshot() lit alors un chat non encore persisté,
not_started et turns[]. Les interfaces et effets pris à cette échéance ne sont
pas un état final. Aucune réussite métier injectée ; le juge reste NONQUALIFIÉ.

Preuve PC R/banc-concession-deepseek-first-20261203-shorttmp :
actual-evidence.json précoce, final-persisted-chat.json sauvé avant cleanup,
final-chat-provenance.json, verdict.json. Le final confirme17reçus et refus
write ; pas de catalogue observé. Ce sauvetage ponctuel ne corrige pas le banc.

Suite : conserver une observation bornée explicite et une capture finale après
fin/arrêt attesté, ne jamais traduire fichier pas encore écrit en jamais démarré ;
témoin différé local sans provider qui livre après snapshot initial. Préserver
limites physiques de timeout et réserves ambiguës, ne pas augmenter budget/délai
pour transformer le verdict. Aucun nouvel appel payé requis pour ce correctif.

## Reprise autonome demandée après rapprochement TTY

Banc seul, Archi/TTY libres de ce lot. Témoin natif local : CallbackLlm retenu
par barrière AVANT réponse, vrai run_teammate via mailbox ; observation initiale
pendant running, puis libération, vrai edit_file tardif et step_done, fin attestée
par l'hôte. Le rapport final doit conserver call_id late-write ET le contenu
relu de late-report.md. Pas de fournisseur, pas de simple écriture de fichier
simulant l'agent, pas de changement max_tokens/délai/budget/modèle/userprompt.
Premier code de collecte reproduit l'ancien comportement snapshot=final pour
acquérir un rouge avant correctif ; pas une nouvelle règle de produit.

Séparer la correction d'observation de l'opportunité d'un éventuel second payé :
ce changement ne modifie PAS le parcours agent, donc ne suffit pas à lui donner
une chance différente. Avant tout autre payé, un changement effectif qualifié
hors ligne du parcours/capacités ou correction d'infrastructure doit être décrit
séparément, mêmes caps/film, aucune hausse de seuil. Le premier essai reste figé.

## Correction qualifiée sur branche

Rapport [17](../03-12-2026/17-observation-provisoire-et-fin-attestee.md).
Rouge f429171a61 :0/1/0 ; correction6129476518 puis raccordf552a1a272,
1/0/0,9.97s,rc0,validation-29cft3kl VERT. Early provisional/running/pending,
final ended/nonrunning/persisted avec late-write et rapport relu vérifiés.
Fenêtre de collecte existante réutilisée sans nouveau délai/modèle/Scope.
Aucun deuxième fournisseur lancé. Ticket garde l'intégration à suivre ;
le défaut est corrigé/qualifié sur branche, pas déclaré posé sur master.
