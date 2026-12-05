# Échange volontaire : entrée, lecture et retour — 5 décembre

## Résultat ciblé

Source qualifiée 45672ba9c18202c6652e97a542f3946d6029bf6e, branche codex/archi-task-exchange-05dec ; produit b660da14eb, dernier delta45672 = témoin seulement. Base5c71/9889/f566, client TTY94cb figé. WT /home/lucied/git_workspaces/archi/05-12-2026-task-exchange. Un seul témoin de bout en bout, trois sessions ordinaires synthétiques, modèles Callback uniquement. Qualification finale1/0/0,7.13s, validation-emgr273a VERT/code0/restes=[]/nettoye=true, poste CPU/32G/j8/confineur. Quatorze générations locales, trois clients sortent0 ; pas de fournisseur.

A et B choisissent Borealis par le graphe existant et la réponse humaine synthétique ; le contrôle choisit Aurora. A prend seulement la référence de B reçue de list_project_peers ; aucun nom/adresse destinataire donné dans sa demande. Le juge déclare les participants avant démarrage mais n’envoie ni demande ni retour.

Observations séparées réellement conservées :
- Entrée B : un message demande-synthetique, id4547a74df173/ordinary-b:7, from=agent:ordinary-a-3cb5e6, by.kind=agent/client=task_exchange (les clés exactes du reçu font foi).
- Lecture B : le texte de cette demande apparaît dans les tours réellement fournis au modèle B avant son appel de retour. b_consumed=true.
- Retour A : un message retour-synthetique, id4547a74df173/ordinary-a:10, from=agent:ordinary-b-011b84, by.kind=agent. Le retour apparaît aussi dans les tours réellement fournis à A (inspection hors ligne du reçu, pas assertion d’un marqueur rédigé par le juge).
- Contrôle : ni send_project_message au catalogue, ni demande/retour dans sa boîte. Une demande et un retour comptés, sans copie de ces lignes par le juge.

La référence de destination réellement émise est résolue en lecture puis au dispatch vers une tâche unique. Le reçu d’envoi reste honnête : delivery.entered=true et id de ligne, started indique seulement le réveil demandé/réutilisé, consumption="not_attested". La lecture et le retour sont établis séparément par le témoin, jamais déduits de ce reçu.

## Autorisation explicitement déclarée et composition

Déclaration privée de fixture <config>/teammate/task_exchanges.json, version1, exchanges[{root,project,participants:[nomDeTache…]}]. Deux tâches nommées pour la même racine et le projet choisi sont explicitement participantes à l’échange réciproque. Ce n’est ni le seul fait de partager un projet, ni un consentement déduit du modèle. La déclaration opérateur est l’autorité de cette fixture ; elle reste en place jusqu’à retrait, sans prétendre être un consentement humain interactif ou un ID d’occurrence immuable après fermeture/réouverture. Les doublons ACTUELS de participant racine/projet/nom sont refusés.

Aucun fichier de déclaration livré par défaut. Absence de déclaration = aucun outil d’échange. Malformation/version inconnue refusée. Les valeurs d’autorisation de la fixture ne sont pas écrites dans les configurations des utilisateurs. teammate.pair/send_to_session et leurs gardes ne sont pas modifiés ; send_to_session est absent de TOUS les catalogues capturés. Le refus par défaut9889 reste intact et n’est pas repeint en vert sur une politique différente.

Gabarit teammate/tools/task_message.mmd : send_project_message(to JSON,text), Rhai construit les arguments, CallTool(post_message,on=task_exchange) applique la capacité bornée de l’hôte. Même GraphTool pour catalogue et dispatch ; surcharge de gabarit et loader/exécution réemployés depuis la façade de lecture. La façade distincte TaskExchangeTools n’est ajoutée que si l’origine participe ; anciennes call/call_in/call_with gardent leur invocation. Step::tool_defs/browser/OutilsDuChat/backend/Pair inchangés.

Au point d’envoi, l’hôte retrouve la tâche appelante par step.files.key, sa clé agent persistée, le projet explicite et la racine actuelle. to doit être une référence d’agent, jamais un chemin ou une adresse fournis par le modèle. La résolution parmi les tâches ouvertes exige une seule occurrence ; autre projet/racine, expéditeur inconnu, autodestination et noms de participants ambigus refusés. La déclaration est RELUE au dispatch : le consentement des deux participants doit encore exister dans le même échange, et chaque nom doit correspondre à l’unique occurrence vérifiée. Le modèle ne fournit ni expéditeur, ni projet, ni by humain, ni gate/approved.

Réemploi post_to_teammate(...,kind=message) avec from=clé agent et to=teammate:<parent>/<task> issus des tâches vérifiées. La même boîte, son flux, son curseur et son réveil existants sont utilisés, sans registre Pair, socket, bus ou protocole de transport parallèle. Le graphe reçoit uniquement ce caller borné ; les mêmes nœuds permis CallTool/RhaiNode, aucun service général de connexion/modèle/fichiers. Le gabarit porte l’outil et la déclaration porte les participants ; le runtime garantit résolution, origine et frontière d’application.

ED recoupé avant diff : aucun verrou, aucune capacité bilatérale déjà qualifiée à réutiliser. RO b660 : aucun défaut concret établi ; déclaration relue à l’envoi, origine/projet/racine/destination unique contrôlés avant publication, invocations étrangères préservées. Cette RO n’est pas un vert de révocation/ambiguïté/concurrence.

## Preuves conservées et correction du double

Contrat et témoin prépubliés82b184700c avant raccord. Rouge de référence9889 = aucune autorité ordinaire, refus teammate.pair ; il demeure distinct de la fixture volontaire. Première passe b6601/0/0,7.16s, validation-uu76n7yv, déjà entréeB/lectureB/retourA et contrôle hors échange. Relecture gratuite des traces : deux appels ToolCall de retour DIFFERENTS émis par le double B après un changement de tour, trois lignes livrées en tout. Ce n’est pas une double livraison du même appel ni un rouge runtime. Première passe conservée intégralement, sans la qualifier rétrospectivement de rouge.

Correction de montage45672 seulement : le double B garde son intention de retour déjà émise dans son état synthétique partagé, au lieu de compter sur la présence du reçu d’outil dans l’historique de chaque nouveau tour. Ajout d’assertions une demande/une réponse pour ce risque distinct. Produit inchangé ; même témoin final vert ci-dessus. Aucun seuil, nombre de pas ou garde assoupli. Cela ne prouve PAS l’idempotence globale d’un modèle réel ou d’une reprise après crash.

## Limites / suite

Qualification locale, deux participants explicitement configurés, même hôte/racine/projet, un contrôle non participant d’un autre projet. Révocation concurrente, ambiguïté réelle, tiers du MÊME projet non volontaire, fermeture/réouverture et transports multi-machine NON exercés. Les vérifications sont avant écriture mais ne forment pas une transaction avec une modification simultanée de configuration/projet. Pas de nouvelle garantie durable ou exactly-once après panne ; aucune couche RPC/reply_to nouvelle. Le message reste un message d’agent, pas un accord humain ni une approbation. La déclaration par noms est limitée à son sens explicite et ne remplace pas un futur modèle déclaré d’identité/relations.

La présence seule reste insuffisante. Le passage effectué ici n’active ni Pair ni droit d’envoi pour les utilisateurs déployés. Pas de PTY, nouveau client, Sairen, fournisseur, service partagé, route publique, file, intégration master, déploiement ou F9. Le ticket multi-dépôts reste ouvert sur ses suites ; aucun parcours réel n’hérite de ce vert de fixture.

## Reprendre / preuves PC

Branche codex/archi-task-exchange-05dec, source qualifiée45672ba9c1 ; produitb660da14eb. Preuves /home/lucied/.cache/rag3weaver-build/archi-task-exchange-20261205/{run.sh,run.log,evidence.json,retour-unique/{run.sh,run.log,evidence.json},manifest.json}. Manifeste SHA256 b9f004577f9da565585c11577a51c4df8500d3e04f597afb5959dfeb9bb810e9. Les reçus finaux conservent actual_send_calls, destination, reçus d’entrée, boîtes A/B/tiers, tours du modèle et catalogues. Anciennes preuves9889 et f566 inchangées. Aucun job/verrou de ce lot actif ; transmettre pin/contrat à TTY.

## Contrat prépublié (conservé)

# Contrat local d’échange volontaire — 5 décembre

Suite autorisée du rapport18, refus9889 conservé. Pas de consentement bilatéral existant qualifié selon ED ; aucun verrou sur catalogue/façade, Step::tool_defs/browser restent réservés C7 et ne seront pas modifiés.

Déclaration privée de fixture <config>/teammate/task_exchanges.json : version1, exchanges[{root,project,participants:[nomDeTache…]}]. Elle exprime l’accord mutuel des tâches nommées pour cette racine et ce projet. L’hôte doit relier ces noms à des occurrences uniques actuelles, à leurs identités persistées, et relire le consentement au point d’envoi. Absente = aucun outil d’échange offert. Aucune valeur livrée par défaut ; pas de droits des utilisateurs déployés changés.

Un gabarit compose la capacité d’envoi avec les seuls to={kind:agent,id:cléDécouverte} et text. Ni origine, ni projet, ni titre humain ne viennent du modèle. La résolution doit être unique, même projet explicite ET autorisation effective des deux participants, sinon refus avant écriture. Réemploi post_to_teammate et son réveil ; message/by agent, jamais approbation humaine. teammate.pair/send_to_session inchangés et non activés. Aucun protocole de transport nouveau.

Témoin unique prépublié : trois clients ordinaires, choix humain/gabarit existants, A découvreB puis demande ; B lit cette demande dans son tour avant de répondre ; A doit recevoir ce retour. Le juge configure le consentement avant démarrage mais n’envoie aucun message ni adresse au modèle. Troisième tâche non participante. L’ancienne absence de capacité9889 reste rouge de référence ; ne pas la convertir en autorisation tirée de la présence.
