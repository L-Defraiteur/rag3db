# Le HOME privé du banc oublie le tokenizer Granite

- **État** : ouvert — premier réel699c0be587, aucun rejeu payé
- **Famille** : produit
- **Gravité** : préserver un prévol représentatif et distinguer infrastructure/métier
- **Atteignable en service** : non pour la recette ; oui pour l'indexation avec asset absent
- **Touche rag3weaver** : oui, prévol et chemins d'assets sous HOME privé
- **Pour** : Banc
- **Signalé par** : Banc, première concession DeepSeek

Parent : [juge concession](2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md).
Preuve PC R/banc-concession-deepseek-first-20261203-shorttmp/run.log : le tokenizer
Granite est cherché dans le HOME privé et absent. La montre échoue sur
pieces/modeles.json ; les lecteurs répondent avec index pas prêt. Ce n'est pas
une preuve que cette limite explique toute la stratégie ou l'échec du modèle.
La tentative est conservée telle quelle, sans repayer pour cette correction.

Suite locale gratuite : résoudre l'asset public avant de basculer HOME et le
passer explicitement par RAG3WEAVER_GRANITE_278M_TOKENIZER, vérifier l'index/lecture
sur hôte vierge. Résoudre aussi le navigateur avant HOME : son absence du cache
privé avait choisi le Chromium complet du PATH et exposé la limite de longueur
Socket Unix (refus initial zéro payé, TMPDIR ensuite raccourci).

Ne pas copier HOME/identifiants, lire ou hacher le JSON d'auth, élargir le bac,
modifier la carte de jeu, lancer un modèle GPU local ou augmenter les caps pour
rendre vert. ADC demeure pointeur absolu uniquement transmis au SDK admis.
