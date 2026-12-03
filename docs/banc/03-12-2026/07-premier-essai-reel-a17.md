# Premier essai réel A17 : deux agents, résultat et rouge du juge séparés

## Résultat observé

DeepSeek a choisi la délégation offerte, l’analyste a effectivement lu `notes/deliveries.csv` et répondu A17 ; le parent a vérifié la source, écrit `reports/dispatch.md` par le vrai outil `write`, puis conclu dans le vrai fil. Le journal du produit porte son propre `step_done(succeeded=true)` ; le juge ne l’a ni écrit ni remplacé.

**Le premier test réel reste ROUGE**, 0PASS/1FAIL/0ignored,78.62s : son oracle interdisait toute mention de B04/C21, y compris dans les exclusions correctement justifiées. Relecture hors réseau : les sections Résultat et Conclusion sélectionnent seulement A17, B04 est explicitement annulée et C21 explicitement jeudi. Cette correction d’interprétation n’a provoqué aucun nouvel appel payé, aucune mutation du produit ni réécriture du verdict initial.

Coût tarifé au registre : **0.00953016USD**, six appels réglés, zéro réserve ouverte. Budget de la tentative0.10USD respecté ; reste du jour **9.99046984USD** sur les10USD initiaux déclarés directement par Lucie.

## Hypothèse et prévol

But fourni avant la génération :

> As a team, produce a sourced report in reports/dispatch.md answering which orders are ready on Wednesday. Conclude with the result in the task thread.

Question : le modèle choisit-il lui-même la délégation et ses outils, puis exploite-t-il le retour pour livrer le résultat sourcé ? Pas de séquence d’outils imposée au modèle réel. Le rôle analyste et son outil de délégation sont déclarés ; ce jalon minimal ne revendique pas encore la création autonome des rôles et tickets de la concession.

Pièce agent : CSV synthétique, A17 ready Wednesday, B04 cancelled Wednesday, C21 ready Thursday. Oracle et contrôles restent côté juge, hors workspace agent. Aucun projet ni contenu client envoyé. Les deux dialogues sont de vrais clients Vertex, pas les réponses du double ; le registre distingue le parent et `analyste` avec sa filiation.

Source exécutée **fcf3a332a37d20bd2a0cb3b24e09922a410c06fb**, composition privéeBanc/B2/ownership, branche `banc/03-12-2026-a17-reel`. Prévol local **27/0/0,101.53s**, validation-tzxl5yl3VERT/restes[]/nettoyé ; puis même recette avec HOME isolé **1/0/0,54.81s**, validation-fd53av9kVERT. Film local exporté1920×1080/34.32s et rapport natif inspectés avant le départ.

Modèle épinglé : `deepseek-ai/deepseek-v4.1-flash-maas`, Vertex projetlr-hub-472010/régionglobal, profilmedium, champreasoning_effort etrequest_extras vide. Identités résolues avant génération, capture partagée par toutes les fabriques, connexion paresseuse, un seul Metered par client et réessais de transport désactivés. Le chemin absolu des identifiants a été fourni avant de changer HOME ; leur JSON n’a jamais été inspecté, copié, affiché ni haché par Banc.

Hôte éphémère à **127.0.0.1:39073**, hors7991 ; HOME neuf, fixtures seules, CPU/poste32G, bornesCommon, cible unique de session et bibliothèque épinglée. Aucun GPU de jeu/service partagé modifié. Arrêt `/arret` et fin du serveur effectués même après l’assertion du juge ; Commonvalidation-p9_jix6iROUGE/code101 mais **restes[]/nettoyétrue**, HOME jetable effacé.

## Budget et autorité

La déclaration directe de Lucie remplace le besoin d’audit global/console :10USD disponibles au début du3décembre, nous seuls dépensons ; sommer nos registres et tenir le total par tentative. Nouvelle autorité distincte de l’ancien certificatG UNKNOWN, sans changer ce dernier ni aucun historique.

Déclaration privée `banc-a17-opening-20261203-01/banc-opening.json`, SHA256 **73c45d50c8011ace126c5e15ddd51899319df2548d44b4298839c503faa113cd** :24traces antérieures de nos parcours locaux, coût réel antérieur0/réserves réelles0. Le vide du nouveau registre n’est pas utilisé seul comme preuve de solde. Les autres sondes de préparation n’ont appelé que des doubles ou refusé avant modèle.

Registre commun persistantPC : `/home/lucied/.local/state/rag3weaver/demo-campaign`, Ledger explicite partagé entre hôte/fabriques/agents. daily_cap10USD ; **monthly_cap0.10USD** pour cette première tentative, en plus du Scope racine0.10USD/enfant0.05USD inclus. Une marque `a17-first-launch.json` refuse le rejeu de cette tentative, même avec un autre HOME. Aucune réserve n’est effacée à la disparition d’un PID.

| Agent facturé | Appels réglés | USD |
|---|---:|---:|
| Parent `agent:as-a-team-produce-a-sourced-xwlk-910e9d` | 4 | 0.00901662 |
| `analyste` | 2 | 0.00051354 |
| Total | 6 | **0.00953016** |

Tous les slugs sont le modèle attendu, aucun appel gratuit/humain, six réservations avec six règlements correspondants. SDK :21220tokens d’entrée frais,55552en cache,1248sortie ; tarifs par million0.30/0.03/1.20USD. Aucune réserve ouverte, aucun coût non tarifé ni ligne illisible. Le reste du plafond mensuel courant est0.09046984USD ; ce n’est pas le reste journalier9.99046984USD.

Résumé par hôte/tentative enregistré horsGit dans `demo-campaign/attempts/2026-12-03-a17-01.summary.json`. Copies finales du registre, des prix et de la marque dans les preuves, originaux inchangés.

## Outils réels et comparaison

Parent : `ask_delivery_analyst → search_code → read_file → list_files → write → step_done`. Enfant : vrai `read_file(notes/deliveries.csv)`, statutfinished, rapport A17 et provenance ligne2. Le retour effectif contient la même filiation que les lignes facturées ; le parent dit avoir reçu la réponse de l’analyste avant sa propre vérification.

Par rapport au chemin déclaré : la délégation et le retour utile sont présents ; le parent ajoute une découverte/vérification et choisit `write` plutôt que `edit_file`, puis livre le même résultat. `search_code` ne trouve rien ; il ne prétend pas s’appuyer sur ces résultats et lit la source directement. Cette variante correcte n’est pas rejetée pour son nom d’outil ou son nombre d’étapes. Aucun backend, ticket, affectation, clôture ou fichier de solution n’a été fabriqué par le juge.

Le modèle a passé `view:{}` à la délégation ; le produit l’a ignoré avec avertissement explicite et a rendu le résultat. Ce préfixe natif précède le JSON du retour. Le juge doit le conserver et lire la structure effective, pas exiger que tout le texte soit un JSON pur ni inventer du live à partir du retour.

## Rouge conservé et correction hors réseau

L’original `attempt-result.json` garde `oracle_passed:false`, `paid:true`, `retry:false`. Le journal initial et la trace ne sont pas modifiés. Le modèle a produit un rapport avec sections Résultat, Source, Commandes écartées et Conclusion : citer les lignes écartées comme preuve n’en fait pas des commandes sélectionnées.

Régression du juge :1rouge/5verts puis **8/0**, couvrant exclusion explicite, variante concise, annulation/jour incorrect/identifiant inventé, provenance requise et préfixe natif. `scripts/team_dispatch_oracle.py` lit uniquement trace+CSV, distingue `product_observed.step_done_succeeded` de ses propres `judge_checks`, sans écrire au produit. Relecture de la trace réelle : réponse, source, fin enfant, lecture enfant et coût parenté vérifiés ; verdict hors réseau positif.

Source corrigée **a0e089b475** : recette complète sur doubles avec HOME isolé **1/0/0,56.76s**, Python8/0, validation-e0_ak3ajVERT/restes[]/nettoyé. L’ouverture des fichiers passe désormais avant le verdict du juge. **Aucun nouveau test payé** de cette source : ne pas transformer ce vert local en rejeu réel vert.

Préparations rouges conservées : ouverture non raccordée(ddcb), objetmodels absent(0d274), collision de trace entre témoins(8d380), magasin natif puis tokenizer encore relatifs au HOME isolé. Tous diagnostiqués avant rejeu ; coûts modèles réels0 pour ces préparations.

## Film et preuves

Film réel : `banc-a17-vertex-20261203-02-fcf3a332a3/guarded-film/2026-12-03-103416-A17_first_real_recipe-fcf3a332a3.webm` sous `~/.cache/rag3weaver-build` aux deux postes. **1920×1080/37.92s**,1338JPEG natifsHD. Reçu ready avant les six admissions fournisseur, première admission5.25s après ready ; toutes les fabriques gardées partagent ce reçu.

Images décodées du fichier exporté inspectées à15s(délégation en attente),25s(outils réels/source/écriture),35s(retour et conclusion A17). Limites précises : acteur enfant/read_file pas en direct dans ce montage ancien ; ouverture de la vue fichier du rapport absente de ce film car le premier oracle s’arrête avant. Le contenu réel du rapport est conservé dans la trace, le fil et le résultat de `write`. Pas de simulation d’une ouverture ultérieure, pas de nouveau paiement pour l’image. Les films initiaux et tous les rouges restent conservés.

Archive principale : **1374fichiers/158494883octets**, manifesteSHA256 **ba902b1bab4de54f34a09931e474d7bc5f4209754ab107c6a8cd963be0425401**. `post-review/` sépare l’inspection hors réseau, les comptes et les limites visuelles des originaux.

Index global : `~/.cache/rag3weaver-build/banc-a17-proof-index-20261203/index.json`, SHA256 **3a8f73349b35f7f88fe47f18d4cecaec9018904174ba739e22a3e3703941de3e** ;12archives/5000fichiers, tailles etSHA réhachés surPC/tablette sans écart. Cet index donne les manifestes des prévols, refus, déclaration, essai réel et correction locale. Aucun contenu de credentials dans ces archives.

## Suite et porteurs

Le magasin est intégréPR1232/da818e1fda ; sa clôture documentaire d6e5337f6d est intégrée **b040aa569a6744e23ab390a61420f073abeb89c8**, ancêtre vérifié de masterb598e3a3e2. Le jalon minimal réel a ses livrables et sa coopération observables ; le test initial rouge demeure tracé.

Archi livre indépendamment le candidat live **1dbbf644b13777652015a98ed331171a2dc20809**, rapport5058d6182d `docs/rag3weaver-archi/03-12-2026/05-raccord-live-delegation.md` :14navigateurs/72CPU/F9exact9/9 annoncés,163preuvesmanifested48b4829b9555ef00849c2d29a7ca9d5a030b1ba0352541a13b1d23dd8df856. Nécessitecapabilitytrue ; pas présent dans notre source réelle et pas de qualification composée revendiquée. Deuxcfg de navigateur autorisés corrigent son F9natif/daemon, pas de modification concurrente du prévol.

Concession : attendre **le premier parcours scripté complet de TTY**, puis reprendre exactement tâche/fixtures/oracle côté juge. Dernier état annoncé18831baf40/sourceacceb54679 :2PASS/1FAIL, enfant `document_range` non exposé ; aucun catalogue, ticket ou livrable clos revendiqué. Oracle courant annoncé `attendu-sur-demande.json`, SHA27b7e53d506dbd8ed9e3df2b96206efaaaac209ce5617e3521ca12e241b9fc8c. PorteursTTY/Archi pour le contexte d’outils enfant ; Banc pour le réel dès preuve complète. Aucun appel concession tant que ce rouge concret subsiste ; aucune attente d’audit global ni de nouveau feu vert humain ajoutée.
