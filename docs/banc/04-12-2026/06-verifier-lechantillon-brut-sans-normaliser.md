# Vérificateur brut corrigé, une nouvelle qualification native verte

## Résultat distinct des rouges historiques

Source **23415bd678**, nouvelle tête et WT Banc04-12-2026-raw-sample-verifier,
branche codex/banc-raw-sample-check-04dec, base184c55bd5a préservée.
Vérificateur sur reçus : **8/0/0,0.05s**, après **0/8/0,0.05s** du critère
historique reproduit83ff88c57b. Implémentation pure8878e1f386, validation-5906ghwl
VERT/restes[]/nettoyétrue ; rouge xzicw6y5 conservé.

Puis UNE seule nouvelle exécution native justifiée : **1/0/0,4.92s,rc0**,
validation-i6s86b8i VERT/restes[]/nettoyétrue. Même parcours public et vrais
outils, pas un nouvel exécuteur : découverte par capacité, contrats, création,
lecteurs effectivement offerts dans le même pas.42→47outils,11appels appariés.
Aucun fournisseur payé ou autre fournisseur de modèle ; callbacks locaux inertes.

Ce vert ne réécrit ni les deux rouges natifs2350668/8f33, ni les deux verdicts
réels ou leurs films. Manifestes anciens et empreintes des2films réels revérifiés.
Pas de nouvelle qualification métier du catalogue, de normalisation ou de GO réel.

## Correction du vérificateur uniquement

Le module concession_sample_verifier.rs est inclus depuis concession_vertex_tests,
lui-même test-only. Diff source depuis184c55 : SEULEMENT ces deux fichiers de
TEST ; aucun changement de runtime, contrat produit, façade, UI, navigation,
film ou dépendance. Le test utilise la même DealerFixture/Agent/Etanche TTY.

Le critère historique attendait columns dans document_range. Le nouveau critère
utilise les colonnes et header de describe_document puis :

- exige path et SHA256 identiques entre description, plage et requête ;
- vérifie la feuille effectivement demandée (ou son défaut documenté), unique
  dans les métadonnées, ainsi que total_rows, start, limite et remaining ;
- exige colonnes physiques nommées uniques, dans le même ordre que le header
  décrit, et mêmes clés dans chaque objet de valeurs ;
- vérifie le rang source de chaque rangée et compare exactement ses valeurs,
  sans conversion de type, avec l'aperçu du même document/feuille/position ;
- hors du conducteur, calcule aussi SHA256 de la pièce réellement fournie dans
  le worktree confiné de la tâche, et lie le contrôle aux vrais arguments et
  call_id persistés. Cette empreinte indépendante n'est pas donnée comme réponse
  au modèle ou comme valeur de cellule.

Le cas est un petit préfixe couvert par l'aperçu : le vérificateur refuse de
prétendre à ce contrôle de valeurs hors de cet aperçu. Ce n'est pas un validateur
produit de toutes les pages. L'ordre des colonnes vient des métadonnées et de
leur header ; la plage est une map nommée, sans ordre ordinal indépendant.
Il ne s'agit pas d'une signature cryptographique de tous les champs d'une
réponse falsifiée de manière cohérente, ni d'un second parseur de XLSX.

## Négatifs qualifiés sur les reçus existants

Chaque négatif exige d'abord la baseline réelle acceptée, puis refuse :

1. Empreinte de métadonnées d'un autre document, bien formée.
2. Chemin de métadonnées d'un autre document.
3. Métadonnées d'une autre feuille.
4. Colonnes de métadonnées décalées, header inchangé.
5. Valeurs permutées entre colonnes, avec noms/largeur inchangés.
6. Position de rangée décalée, données inchangées.
7. Feuille demandée étrangère, et empreinte source externe incorrecte.

Avec le positif,8tests/0échec/0ignoré. Aucun appel de modèle, copie DB ou nouvelle
exécution du scénario pour ces contrôles de JSON déjà conservés. Les erreurs
ne sont pas réparées en silence : le contrôle les refuse.

## Nouveau témoin natif et trois niveaux visibles

Le conducteur réemploie le critère après les8verts ; ce sont les mêmes API et
arguments documentaires que dans le dernier essai public. Le juge recoupe les
arguments du véritable appel persistant et la cible créée par cette tâche ;
aucun backend ou argument non offert n'est forcé.

Document lu : SHA256
b883ce6314e7cb49bce54e29b9bf25a4b281f4edb5c00277f87866d3dcfbe52e,
confirmé contre les octets de la pièce d'entrée, hors conducteur. La preuve
native-raw-sample-verification.json porte source_fingerprint_checked=true,
12colonnes,2rangées, business_normalization=false et business_header_inference=false.

| Niveau observé | Ce qui est conservé |
| --- | --- |
| Header déclaré par le lecteur | Bandeau «Export Stock VO…» puis noms générés column2…column12 |
| Première rangée brute retournée, row=1 de l'API | Réf,Marque,Modèle,etc., comme VALEURS des cellules |
| Rangée brute suivante, row=2 de l'API | Première donnée, dont VO-00018/MINI/mini,etc. |

Le critère ne renomme pas les champs du produit avec la rangée des libellés et
ne détecte pas automatiquement un entête métier. Il vérifie seulement les
rattachements bruts et les positions de ce document. Pas de conversion HT/TTC,
normalisation d'énergie, transformation persistée, entité ou catalogue parallèle.
Le nouveau step_done du double qualifie ce contrôle de lecture brute, rien de plus.

## Preuves et reprise

PC : ~/.cache/rag3weaver-build/banc-raw-sample-verifier-{red,green}-20261204,
puis banc-raw-sample-native-20261204. Dans ce dernier : verdict.json,
native-raw-sample-verification.json, capacity-discovery.json,
capacity-final-observation.json, tool-receipts.json et validations.
Manifeste32pièces SHA256
**6e399746978d4c3b348090eb74f723d09e39f9ce42cb95a843fac60327d9e9a1**.
Liste explicite, tmp/HOME/caches/identifiants exclus.26pièces de l'ancien paquet
recalculées sans écart ; les deux films réels conservent leurs empreintes.

Aucune troisième tentative réelle, hausse de seuil, ouverture de fournisseur,
modification produit ou dépôt en file. Le parcours brut est maintenant qualifié
sur cette tête ; la découverte autonome par vrai modèle et la normalisation
métier restent des qualifications distinctes, sans nouveau paiement engagé.
