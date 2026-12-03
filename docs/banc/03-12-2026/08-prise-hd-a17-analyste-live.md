# A17 scripté HD : analyste et lecture avant retour

## Résultat et périmètre

La prise montre la demande, la délégation, **analyste / read_file / notes/deliveries.csv avant son retour**, puis A17 et le rapport ouvert dans la vraie UI. Modèles doublés uniquement ; outils, fil, lecture, écriture et oracle A17 réels. Aucun événement ni texte produit n’est injecté par le juge. Aucun nouvel appel payé.

Mandat direct de Lucie : composer le raccord live qualifié `1dbbf644b13777652015a98ed331171a2dc20809`, interface/limites du rapport Archi05 source `9fea5e34ff`, activer explicitement `streams_events:true` pour le rôle privé analyste, vérifier les images exportées et transmettre film et temps de lecture. Ce chantier est indépendant du correctif `document_range` TTY/Archi.

Branche privée `banc/03-12-2026-a17-live-hd`, même worktree et target de session Banc. Composition sans conflit de `1714784f37` et `1dbbf`, merge `e09918cc89` ; aucun import du routage concession `46ffa`. Source finale `355060f25fa64ffc586619eae40b28bf3e3038d9`. Sources UI et bundle d’Archi conservés, `node build.mjs --check` vert sur PC.

## Preuve discriminante et rouges conservés

Une condition variable retient le double enfant au second `generate`, après réception du vrai résultat `read_file` contenant les trois lignes CSV. Avant libération : enfant retenu, aucune conclusion parent, un seul appel HTTP enfant entré ; ligne DOM native visible, même acteur/run/call dans l’API du vrai fil. La seconde réponse HTTP enfant n’a pas encore commencé. Le juge libère l’enfant après la pause ; une garde le libère également en cas d’échec. Attente et suite bornées.

- `8a4695f0db` : refus de compilation du harnais, helper HTTP déjà JSON ; corrigé dans `16c00e850e`.
- `16c00e850e`, capacité `false` : rouge fonctionnel **0/1/0, 47,90 s**. Lecture réelle atteinte et enfant retenu, mais DOM absent et aucune action enfant dans l’API. Film et verdict conservés, portée nettoyée.
- `d1c4b05cea`, capacité `true` : **1/0/0, 122,63 s**, Common `validation-6jgiw2v2` VERT, aucun reste, nettoyé. Premier film live 1920 × 1080 / 74,84 s conservé.
- `355060f25f` replie uniquement les détails techniques natifs après le retour pour laisser lire le fil ; aucun changement de runtime, donnée, oracle ou outil.

Le modèle scripté attend 4 s à chaque réponse pour le cadrage. La pause après lecture est une barrière de preuve du double, pas une durée de réflexion attribuée au vrai modèle.

## Isolation conservée

Sur la même composition `d1c4b05cea` : **3 CPU / 0 / 0** (0,01 s) et **3 navigateur / 0 / 0** (8,46 s), Common `validation-hwiytvoc` VERT, aucun reste, nettoyé. Modules d’Archi inchangés : tâche B du même backend exclue, collisions de call_id séparées par run, borne 512 explicite ; remontée live native, refus budget zéro sans callback ni fausse lecture, capacité false sans exposition. Les seuls deux ajouts entre cette qualification et la prise finale sont le commentaire et le geste de repli des détails dans la recette Banc.

## Film final et temps de lecture

Prise finale **1/0/0, 120,01 s**, Common `validation-m88par62` VERT/code0/restes[]/nettoyétrue. Film VP8 **1920 × 1080 natifs, 75,00 s**, toutes les **1430 images JPEG** HD. Capture prête avant les six générations locales vérifiée par horodatages ; `actual_model_calls:false`. Registre réel commun SHA identique après fermeture de la portée.

Film ajouté sans remplacer les anciens : `démos/2026-12-03/07-ruche-A17-analyste-live-HD-scripté.webm`, accompagné de `07-ruche-A17-analyste-live-HD-scripté-lecture.md` et `-temps.json`. Original et paquet identique sur les deux postes : `~/.cache/rag3weaver-build/banc-a17-live-hd-demo-20261203`.

| Étape | Repère film approximatif | Pause mesurée |
| --- | --- | --- |
| Demande | 2,56–6,67 s | 4,07 s |
| Analyste et vraie lecture, avant retour | 20,91–29,22 s | 8,30 s |
| Retour et fil achevé | 46,56–52,66 s | 6,10 s |
| Résultat A17 | 52,76–57,94 s | 5,18 s |
| Source CSV dans la vue File | 58,36–63,54 s | 5,18 s |
| Rapport dans la vue File | 64,74–72,96 s | 8,22 s |

Huit images décodées du fichier terminé inspectées à taille native : demande, début/milieu/fin de la pause analyste, retour, résultat, source et rapport. Le nom, l’outil et le chemin sont lisibles avant retour ; le rapport ouvert cite A17 et sa source. Les détails JSON sont repliés après retour par geste UI natif, sans modification des données. Les cartes et 4,12 € du premier écran sont un spécimen UI, pas notre registre ni une preuve de tâche autonome.

Les identifiants JPEG et durées des pauses sont dans `reading-stages.jsonl` ; repères rapprochés des durées concat originales, avec quantification à 25 images/s. Aucune coupe, accélération ni annotation incrustée.

## Conservation et transmission

Cinq archives PC/tablette, **3602 fichiers** vérifiés taille/SHA, zéro écart. Index `~/.cache/rag3weaver-build/banc-a17-live-hd-proof-index-20261203/index.json`, SHA256 `fdacb398fe544a6d7ce1888a2ad3be1e4abdfa99432e8a9dd6fcbb7e5467e0ad` ; contient les deux rouges, première prise live, isolation et prise finale.

Prise finale `banc-a17-live-hd-final-20261203-355060f25f/proof-manifest.json` : **1470 fichiers**, SHA256 `d26802fc03aad43dd352d997561946a2f0164bc5767fc2ea43e3d56a6685cf73`. Paquet démos : **11 fichiers**, SHA256 manifeste `583c38eb3834277c02a27a762ca56ad1daeb094a6f91e3239ce02aee4c0705b2`. Film SHA256 `f262c5f2c4280a5880a6ecea07d15506cf0c6bb59c45999d4349dc155ffbcc6d`.

Archives privées hors Git ; répertoires temporaires/hôtes jetables exclus. Films et traces antérieurs conservés. Source de recette publiée sur la branche Banc, sans prétendre une intégration master ou un nouveau F9 produit ; qualification de composition limitée aux contrôles décrits ici.

## Frontières et historique

Le registre du film est privé synthétique. Le registre réel commun est contrôlé par SHA avant/après et doit rester identique. Le coût réel antérieur **0,00953016 USD**, son film **37,92 s**, le test initial **rouge** et la relecture hors ligne aux cinq contrôles verts du [rapport07](07-premier-essai-reel-a17.md) restent séparés et inchangés. Cette prise scriptée ne remplace ni le film réel historique ni sa limite de visibilité.

Pas de GPU, 7991, service partagé, nouveau prestataire ou identifiant inspecté. Exécution PC sous poste CPU / 32G / bornes Common. Aucun verdict concession ni qualification d’orchestration autonome déduit de ce témoin.
