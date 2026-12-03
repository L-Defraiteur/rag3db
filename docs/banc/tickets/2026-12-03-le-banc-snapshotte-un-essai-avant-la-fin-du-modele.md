# Le banc snapshotte un essai avant la fin du modèle

- **État** : ouvert — observé premier réel699c0be587
- **Famille** : qualification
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
