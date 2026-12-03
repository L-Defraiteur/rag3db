# Premier rouge concession : limite de sortie, JSON et délai racine

## Reprendre et périmètre

Revue **hors ligne uniquement sur luciepc**, depuis les preuves Banc `~/.cache/rag3weaver-build/banc-concession-deepseek-first-20261203-shorttmp`. Source exacte **699c0be587b82d64cc16ed754bb09f5f14f6cf02**, runtime f6d002 composé par Banc. WT `~/git_workspaces/archi/03-12-2026-concession-first-offline`, branche `cx-archi-concession-first-offline-03dec-r1`. Aucun appel fournisseur, rejeu de démo, build/test, modification de seuil, de file ou de code produit. Banc garde film, trace, verdict et coût. Ticket existant [juge concession réelle](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md).

Dérivé de lecture PC : `~/.cache/rag3weaver-build/archi-concession-first-offline-20261203/diagnostic.json`, SHA256 **e8fee3448bfc1a8d132c064065c0061243f4fd6d03c4cc58b2162b9f5a77e898**. Il contient les valeurs, liens et empreintes des pièces lues, pas une nouvelle réponse modèle ni des trames SSE reconstruites. Les originaux Banc restent inchangés. Aucun film ni archive copié.

## Écriture Python : limite effective atteinte

Le dernier appel fournisseur du premier pas est `LlmCall.iteration=10`, run `agent-1a23db54fa5-6`, journal compressé `runs/dba13110af5d/agent-1a23db54fa5-6.json.zst`. Il dit **finish=MaxTokens, provider_finish=length, max_tokens=8192, completion_tokens=8192, ms=98155**. La requête capturée avant generate `model-inputs/0009-orchestrator.json` porte aussi max_tokens8192, comme le profil source réel. La politique de pas mentionne40000 mais cette valeur n'est pas la limite effective de cette requête. Aucun relèvement n'est proposé.

Il annonce `write`, ID **call_0adc3d3d2bd441df8da75550**, chemin `catalogue/preparer_donnees.py`. Les paramètres offerts sont bien path/text ; le refus est un **décodage JSON**, pas une erreur Python ni un outil absent. Le corps est inachevé, finit au milieu de `par`, mesure **6887 caractères /6927 octets UTF-8**. SHA256 des arguments **7fb0eff46e1ef0d5c1057f9eec5605e4f2c2d6b5adc13133a3b80c8751feadc9**. Le résultat outil est `EOF while parsing a string at line 1 column 6927`, okfalse, en100ms. Ne pas exécuter/réparer ce Python pour interpréter le refus.

Le finish fournisseur length et l'usage8192/8192 attestent la borne de sortie atteinte. Ils ne mesurent pas la répartition des jetons entre raisonnement, texte et arguments ; reasoning_tokens=0 ne prouve pas l'absence de raisonnement. La trace reasoning est elle-même bornée (`reasoning_cut=true`). Le champ context_window32768 est distinct du plafond de sortie ; aucun ContextOverflow n'est le refus observé.

## Assemblage : ce qui est comparé et ce qui manque

Le JSON `LlmCall.raw` **n'est pas une capture du réseau** : son producteur `agent.rs:2094–2112` le construit à partir de `Finish.tool_calls`, déjà assemblé. La trace borne les arguments à8192 mais `arguments_cut=false` ici. Les octets de ce snapshot sont strictement identiques à ceux de ToolCallStarted puis du chat persisté ; cette comparaison exclut une réécriture/perte **après le Finish assemblé**, pas une faute dans l'assemblage historique avant lui.

`openai_llm.rs:1648–1704` rattache les deltas par id/index/dernier appel, puis append les fragments arguments. `:1803` conserve les appels et marque MaxTokens pour reason length. **Les deltas/trames SSE individuels de cet échange ne sont pas conservés dans ces preuves** : impossible de rejouer exactement leur concaténation ou d'innocenter absolument ce réassembleur. Aucune preuve positive d'une perte de fragment runtime n'a été trouvée ; une modification du concaténateur n'est pas justifiée par cet EOF seul.

`agent.rs:2246–2254` prévoit explicitement de faire passer les arguments tronqués à l'outillage pour obtenir une erreur lisible. Le traitement cut_relaunch de MaxTokens est dans la branche sans appels (`:2182–2235`) ; il n'est pas un mécanisme de réparation JSON des appels partiels. La sécurité du parseur doit rester stricte.

## Délai attesté : Scope du contrôleur, pas enfant bloqué

Le manifeste réellement reçu par read_declaration, conservé dans le chat, déclare `teammate.delegation={max_depth:1,max_usd:0.1,timeout_s:120}`. Source `teammate.rs:3293–3303` : ce Scope racine est créé une seule fois avant la boucle de pas ; le pas suivant ne remet pas son échéance à zéro. `usage_ledger/delegation.rs:99–101` compare Instant et deadline ; son commentaire précise **admission seulement**, pas annulation physique du fournisseur en vol.

Le premier run commence à1796331622311ms. La dernière réservation modèle est à22:02:04.127+01:00, environ102s après ce départ, puis la génération dure98.155s et finit length vers22:03:42.283. Le premier run finit en200082ms. Ce n'est **pas** une configuration200s : la limite déclarée est120s, et son dépassement est constaté à l'admission suivante, après un appel déjà engagé. L'Instant d'échéance exact n'est pas dans la preuve ; ne pas inventer son horodatage monotone ni un arrêt physique à120s.

Après l'erreur write, une entrée modèle0010 est enregistrée, mais aucun nouvel LlmCall/réservation n'aboutit. Les pas2/3 (runs agent-1a23db86522-31 et agent-1a23db874e5-32) durent7/8ms, sans LlmCall. Le journal de fin dit `delegation timeout reached` et trois pas échoués. Les20 lignes de **cette** tentative (pid1184397, run Ledger team-1a23db54f89-5) sont dix paires réserve/solde ; les lignes A17 antérieures ne sont pas des appels concession.

Aucun appel de délégation enfant n'apparaît dans les outils de ce premier pas ; les trois runs agent conservés sont des racines `chat:dba13110af5d`, parentnull. Les événements de fabrique small ne prouvent pas une génération enfant. Il faut donc parler du **délai B2 racine** ici, pas d'un équipier bloqué. La trace atteste un refus d'admission ultérieure, pas un timeout réseau du dernier appel (qui rend length).

## Premier contrôle et correction bornée justifiés — non exécutés

1. Avant toute retouche du réassembleur, étendre les témoins SSE gratuits existants : même call_id, arguments JSON complets répartis autour des échappements et Unicode, puis variante volontairement incomplète terminée par length. Comparer les arguments du Finish et la trace/hash ; vérifier qu'une trace bornée ne devient pas le payload d'exécution. Ajouter, si une campagne future est autorisée, une empreinte/longueur/ordre des deltas avant assemblage sans headers/credentials ; cela ne justifie aucun appel payé maintenant.
2. À frontière Agent, un témoin MaxTokens+arguments JSON incomplets doit conserver le coût, l'annonce et son résultat d'erreur associé à l'ID, refuser toute mutation avec ce payload, et rendre explicitement la **sortie tronquée** plutôt que la seule faute JSON opaque. Si le Scope reste admissible, la primitive de relance bornée peut demander une écriture plus petite ; si le Scope est expiré, aucune relance. Pas de réparation automatique, de hausse de8192 ni d'exécution du Python fourni.
3. Contrôle temporel natif avec horloge de test : admission avant120s, retour tardif après l'échéance, puis refus terminal du même Scope **avant un nouveau pas modèle** ; pas de remise à zéro ni trois tentatives incapables de réussir. Réutiliser check_at/deadline existants, sans relever120 ni confondre ce contrôle avec annulation physique du fournisseur. Une vraie annulation en vol reste une autre garantie B2 à qualifier, pas déduite de ce journal.

Ces contrôles sont **spécifiés, non écrits/non joués** dans ce lot documentaire. La première correction produit doit porter classification/reprise du résultat tronqué et arrêt terminal du Scope expiré selon le témoin gratuit, plutôt qu'un changement de seuil ou un patch spéculatif du concaténateur. L'absence de trames laisse l'assemblage historique non validable complètement.

## Limites des autres preuves

`actual-evidence.json` est le snapshot vers180s fourni par Banc, encore marqué not_started par le helper : ce n'est pas la clôture du modèle. La preuve finale est final-persisted-chat.json (87465octets, SHA86c37ad7ccbcebb3b22601b7e0d786429a04d597fae55ea0fd1be1d0e93ee4df) et les journaux de runs. Son artefact de provenance confirme ce SHA. Le verdict métier NONQUALIFIÉ pour mapping manquant reste celui de Banc ; il n'est ni effacé ni requalifié ici. Film/capture et coût restent sous sa responsabilité. Le refus TMP/socket long de la préparation précédente est distinct de cet essai shorttmp.
