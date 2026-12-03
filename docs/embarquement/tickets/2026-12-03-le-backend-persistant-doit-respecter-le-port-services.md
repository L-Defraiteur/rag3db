# Le backend persistant doit respecter le port Services

- **État** : ouvert, préparation PR46 qualifiée sur PC ; intégration/CI native en attente
- **Pour** : embarquement ; contrat HTTP figé par Arbre
- **Famille** : produit
- **Gravité** : moyenne : les ports Services ne peuvent pas consommer l'ancien modèle minimal
- **Atteignable en service** : non pour ce backend préparé, feature éteinte ; les ports manquants rendent503
- **Touche rag3weaver** : oui, usage du catalogue natif de la bibliothèque, sans modification moteur

Parent : ticket Directory persistant du2décembre. Le volet HTTP/console a été
livré séparément PR43/main8040ce5 et PR44/mainc8449cd ; cela n'intègre pas le backend.

Le modèle minimal Service id/name et son upsert PR41 ne satisfont pas le port
Result complet créé par Arbre. La préparation distincte PR46/3e1845f apporte
ServiceDirectory sur le même cache, tenant/budget/limits/date persistés, création
neuve/update seul, existence+mutation+retour committé dans la transaction et
lecture sans base. Migration explicite des anciens schémas, sans dates inventées.

Codeaa29924 : huit nouveaux natifs/HTTP rouges puis verts,137natifs+122sans feature,
0ignoré. Le témoin UInt64 a aussi prouvé un refus réel des limites Key par le
mapper signé ; codec de représentation canonique commun Key/Service, pas de float
ni changement HTTP.16preuvesSHA256ca7739977491c0152a5c5aecb1efeb44fc56b14b3ef4e6be7013461290828830.

Rapport : docs/embarquement/03-12-2026/02-adaptateur-services-persistant.md.
Source/service_context inchangée, console principale préservée, branche PR41 intacte.

Pour clôturer : choisir le couple final, atterrissage lexical et vraie CI native
après publication/accès/activation SDK réservés à Lucie ; intégration contrôlée et
migration explicite avant toute donnée ancienne. Une CI ordinaire qui ne joue pas
native-store ne suffit pas. ServiceUsage/admission réelle restent lot5 ; le1313
du témoin POST est une fixture explicite, pas de compteur réel. Aucun déploiement
ni service/clé réelle modifié par cette préparation.
