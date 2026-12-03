# Réception du journal d'agent : le propriétaire du témoin

## État et frontières

Code figé f8b31dab7a8fc9ec9f509655a23dfe5e67c3b13a, branche
cx-archi-witness-owner-03dec-r1, base master d4a3b27e25. Branche de preuves
séparée cx-archi-witness-owner-preuves-03dec-r1 : aucun changement de produit.

13/0/0,8.35s, portée validation-te3oo73x VERT0/restes[]/nettoyétrue :
2 nouveaux témoins ownership/journal,10 du journal,1 FD original. Aucun
provider, navigateur, service partagé ou scope B2 touché. L'attestation exacte
check_features et le résultat du nouveau couple Banc seront notés ci-dessous ;
ni atterrissage ni qualification globale IDE ne sont déduits de ces13verts.

## Rouge du Banc préservé

Source016892e8bb, compte réel des générations, identité/capture et refus cap0
conformes :12/1/0,49.64s, validation-y2i8apz_ROUGE101/restes[]/nettoyétrue.
Le journal agent du refus enfant a5tours dont step_done ok, mais debut/finNULL,
aucune partition durable. Catalog/publication default/default ; pas de preuve
d'un déplacement de cellule. Rapport Banc03-12/02 publiéab3c81ff85, archive762
fichiers PC/local manifeste de9088a8d380474ca3176fb3884e2072f1eae886178e601d9e6f7851f7e32bb0.
Ce rouge n'est pas effacé, ni assimilé à un défaut du Scope de ressources B2.

## Mécanisme reproduit avant correction

watched_by_its_witness inscrivait le même host dans WITNESS_HOSTS de chaque
fil appelant, y compris via start_teammate depuis un chat auxiliaire. Au retour
de ce fil, DropWitnessHosts appelait shutdown global alors que le témoin
propriétaire vivait encore. journal.vider mettait ferme=true : noter(bus)
ignorait ensuite les événements, tandis qu'ajouter(chat) enrichissait encore
pending. Un ajout direct ne prouve donc pas la réception du bus.

Source de témoins13c185d999 publiée avant fix :2 échecs fonctionnels/0 succès/
0 ignoré,2.01s, validation-lwrc43bs ROUGE101/restes[]/nettoyétrue. Le vrai
start_teammate est appelé depuis un fil transitoire, sans ouvrir de backend ;
son propriétaire garde son Arc et reste vivant. L'hôte est marqué shut_down et
le vrai Agent exécuté ensuite ne donne aucun journal malgré son début/sa fin.
Aucun délai navigateur ou argument de modèle n'est changé pour obtenir ce rouge.

## Correctif et invariant

En cfg(all(test,unix,feature=code)), un OnceLock<ThreadId> retient le premier
fil qui inscrit cet hôte comme son témoin. Les autres fils peuvent l'utiliser
et démarrer ses tâches ; ils ne s'inscrivent plus comme propriétaires de sa
fermeture. Le registre ne conserve qu'un Weak ; la fin du vrai propriétaire
continue de fermer ses bases, prouvée par le témoin FD initial resté vert.

Le code de production de shutdown, la réception du journal, le bus, les cellules,
Scope B2, les compteurs et l'UI ne changent pas. ED conserve Thread.tsx et sa
correction d'ancre. Les deux nouveaux tests et les tests existants sont rejoués
sur le même fichier de témoins, aucune assertion affaiblie.

Ce mécanisme de fixture est établi par les rouges/verts CPU. Son implication
précise dans le rouge historique Banc reste à confirmer par le nouveau couple ;
on ne fabrique pas une chronologie shutdown absente des traces initiales.

## Reprendre

WT privé deux hôtes ~/git_workspaces/archi/03-12-2026-witness-owner. PC détaché
sur le code exact ; tablette sur la branche de preuves. Target unique session
R/archi-witness-close-02dec-target (R=~/.cache/rag3weaver-build), repris par la
garde commune après quiescence de B2, sans purge manuelle.
Poste cpu32G, timeout, Cargo-j8 ; jeu ciblé rag3db-native,code,daemon sans défaut.
Lib épinglée rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF.

Ticket ouvert : ../tickets/2026-12-03-un-fil-auxiliaire-peut-fermer-le-journal-du-temoin.md.
Banc a reçu le SHA qualifié pour composer son nouveau couple ; ses fixtures,
assertions journal/capture/coût et anciens rouges restent sous son contrôle.
Aucun dépôt ou ordre de file modifié ici. Dépôt/intégration/clôture à constater,
sans réutiliser une attestation d'une autre tête.

## Attestation exacte et preuves

Sur f8b31dab7a, arbre propre et sous-module initialisé : check_features VERT9/9,
code0. Journal R/archi-witness-owner-f8b3-features.log,
SHA2560af467fc8138ae8340bd794c517227308bfa43f62561fd8f16f3514b9c4a5acd.
Journal des13témoins :62e6e3d1d1043f194444d4a2a0b2b96c60e2c5ead25c4856a60d8cd3d7c101e9.

Archive28 fichiers locale R/archi-witness-owner-proofs-v1, copie PC
R/archi-witness-owner-proofs-copy-v1 ; réhash intégral0écart. Manifest SHA256
4f71d478580c4f9fcf38b8f53f0ed3e479eef387b698b90dfd9e257ce0db8970.
Rouge, verts, codes,2portées,9journaux de configurations,2sources et provenance
exacts conservés hors target ; aucune recomposition de journal.

## Retour Banc, portée exacte

Couple4cc3793906 (B2e80c + les3commits de ce correctif) :13/0/0 IDE/gardes/daily
33.37s puis2/0/0 ownership0.25s, validation-6me4lv63 VERT0/restes[]/nettoyétrue.
Les journaux agent sont durables pour les2parcours, aucun agent pending ; A17
avait encore un graphe reindex_on_change pending au point de trace, pas un
journal agent manquant. Le confineur reste sans résidu après fin/nettoyage.
Preuve Banc579 fichiers PC/local, manifest
f225761477eb0d8d63dd50d0960f14d46817b86ab784ce8662127188b23e6115.
Ces constats sont attribués au nouveau couple, pas repeints sur les anciens rouges.

Banc a ensuite publié b56ef59dc5, correction de double seulement : la réponse
auxiliaire {} était invalide pour le schéma du scout (log toléré) ; elle donne
maintenant knows1/queries[]/usagesvide conformément au contrat. Sa qualification
finale précède son archive ; ce rapport ne la déclare pas déjà verte. Aucun
produit ou provider réel ajouté dans ce delta.

## Bilan final reçu et dépôt confirmé

Banc a publié52e2e8eea5 après qualification de la sourceb56ef59dc5 :13/0/0,
34.84s, validation-n1tgw7tv VERT0/restes[]/nettoyétrue, aucun log scout invalide.
Les journaux agent sont durables pour A17 et refus enfant0, aucun agent pending.
Archive619fichiers PC/tablette identiques selon vérification intégrale du Banc,
manifestee3620736eb583dba778c7a3321755025530dd1df4d1b010dcb9ea51fc3466b3.
Ce bilan final du couple ne remplace ni les rouges archivés ni une attestation
F9 complète du couple ; aucun modèle réel ou prévol réel n'en est déduit.

Lucie confirme le dépôt par orchestration : archi-witness-owner-03dec,
queue.tsv sourcef8b31dab7a8fc9ec9f509655a23dfe5e67c3b13a, témoin CPU/lib
et attestation exacte0af467fc...a5acd. Le ticket reste ouvert jusqu'à
intégration/ascendance vérifiées. Aucune autre opération de file ici.
