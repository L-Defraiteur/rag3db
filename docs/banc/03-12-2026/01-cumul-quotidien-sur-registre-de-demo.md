# Cumul quotidien indépendant : un registre de démo pour les hôtes jetables

**Qualification finale sur5560e1f4e9 :6PASS/0FAIL/0ignored,4.17s.** Common validation-1o28alka : VERT/code0/restes[]/nettoyétrue. Les hôtes et tentatives partagent un registre synthétique durable, avec changement de processus. À9USD dépensés, une borne1.5USD est refusée avant génération ; reste1USD. Un appel borné1USD épuise ce reste, puis tout nouvel appel est refusé. Coût inconnu après corruption ou réservation abandonnée : UNKNOWN,0callback.

Suite du [ticket existant](../tickets/2026-12-02-deux-agents-terminent-une-petite-tache-dans-l-ide.md) et du [montage gardé](../02-12-2026/08-fabriques-gardees-dans-le-parcours-ide.md). Aucun Vertex ni fournisseur réel. Les montants sont ceux du registre synthétique, pas un relevé du solde réel de campagne. La preuve porte sur son jour UTC2026-12-02 ; rédaction à la reprise du3décembre en Europe/Paris.

## Dépendance et périmètre

PR1186 ed-daily-cap,75c2e02387933bd0e2051731c7c821521c57585c : ascendance origin/master et landed.tsv vérifiées. Le lot a été reposé depuis ce master, sans force ni suppression de l’ancienne branche : `banc/02-12-2026-cumul-quotidien`, même worktree et target de session. Les preuves fd06 et les lots en cours sont préservés.

Aucune modification de usage_ledger, MeteredLlm, AgentTurnNode ou des adaptateurs. Le helper de banc daily_demo_registry fournit une destination commune au Ledger existant et contrôle la politique/prix/identité du contrôleur avant appel. Archi garde le raccord B2 ; witness-hosts-close-2 reste en file au relevé.

## Registre durable et chaîne de génération

Le dossier demo-registry/usage et son prices.json restent **hors des homes jetables**. Chaque hôte est configuré explicitement par with_ledger ; recréer le processus, le Ledger ou son home ne crée pas une nouvelle enveloppe de dépense. Les cinq homes du scénario sont supprimés après arrêt de leurs seuls backends privés ; le registre survit. Le second processus rouvre le même chemin absolu, sans Arc ni compteur mémoire commun.

Politique de fixture : USD, daily_cap10, monthly_cap100, free_private_hosts=false. Trois slugs synthétiques au tarif artificiel0.5USD par token de sortie ; entrée0. Les doubles annoncent au plus3tokens, dans max_tokens. Ces prix servent à atteindre la borne avec quelques appels et ne représentent aucun tarif Vertex. Les adresses locales restent facturées par cette politique, vérifié par free=false dans les lignes.

La chaîne conserve les fabriques du montage et leurs identités figées : identité source/client → CaptureGate → contrôle du registre et attribution du contrôleur → **un seul MeteredLlm** → callback local. Une seule paire reserve/settle par génération admise ; aucun Scope.reserve ajouté. La capture et sa sonde encodeur précèdent les admissions. Les films affichent directement dépensé, restant et compteur de callbacks ; la frame du refusC a été relue :9.00USD/1.00USD/0callback, cause daily cap visible.

Le reste est dérivé des lignes Ledger et de leurs tarifs, sans compteur monétaire parallèle. Le helper refuse une politique modifiée, les lignes illisibles/non tarifées, les appels sans usage ni borne et les réservations abandonnées non réglées. UNKNOWN ne devient pas un montant disponible.

## Tentatives et processus

| Tentative | Dépensé avant → après (USD synthétiques) | Reste | Callbacks | Nouvelles lignes |
|---|---|---|---|---|
| A : parent, analyste, auxiliaire |0 →4.5 |5.5 |3 |6 |
| B : même registre, autre processus |4.5 →9 |1 |3 |6 |
| C : borne1.5, reste1 |9 →9 |1 |0 |0 |
| D : borne1, consommation exacte |9 →10 |0 |1 |2 |
| E : enveloppe épuisée |10 →10 |0 |0 |0 |

PIDs de la passe finale :211613 et211991. B démarre après disparition du homeA et reprend4.5USD ; ses réserves/règlements restent comptés après sa sortie. C et E ne laissent ni appel fournisseur local ni réserve nouvelle. Le plafond mensuel100 ne masque pas le refus quotidien10.

Le scénario partage un seul registre entre A/B/C/D/E. Les autres témoins utilisent leurs propres fixtures de registre. Cette preuve entre hôtes/processus est séquentielle sur luciepc ; elle ne revendique pas un déploiement comptable entre postes physiques.

## Identités facturées

Le contrôleur synthétique fournit agent/session/run avant MeteredLlm : agents demo:A:{orchestrator,analyste,auxiliary}, demo:B:{orchestrator,analyste,auxiliary}, demo:D-exact-rest:orchestrator. Sessions demo-attempt:{nom}, runs demo-run:{nom}:{rôle}. Un contexte humain ambiant entoure les appels pour vérifier qu’il n’exempte pas ces agents : les14lignes gardent toutes human=false.

Vérification complémentaire des14lignes : agent/session/run/PID correspondent exactement aux acteurs attendus de leurs tentatives ; réserve et règlement ont le même id et la même attribution ;7paires,7agents admis, aucune entrée human/unattributed, aucune réserve ouverte. Par agent :1.5USD pour chacun des six acteursA/B,1USD pourD. Les identitésC/E refusées ne sont pas facturées.

Les identités proviennent ici du contrôleur de test. La propagation des identités et budgets depuis une véritable délégation AgentTurnNode reste à qualifier dans B2. Le témoin quotidien exerce directement les deux fabriques de l’hôte privé avec leurs doubles ; la compatibilité du parcours IDE A17 est vérifiée séparément, sans lui attribuer cette facturation synthétique.

## Rouges, échecs et verts conservés

| Source | Résultat et première cause |
|---|---|
| dc3f6eba35 |compilation refusée : import inutilisé, aucun rouge fonctionnel déduit |
| 535efc91db |1FAIL/0ignored,0.00s : hôte neuf avec registre privé reprend0 au lieu1.5USD ; validation-9fzu3_fw |
| 3d1dfda33f |compilation refusée : type du compteur d’usage synthétique corrigé, aucun modèle appelé |
| 06adaa8018 |5PASS/0ignored,5.87s ; cas réglés entre hôtes/processus ; régression IDE A17 gardée1PASS/0ignored,23.10s ; validation-boxig61p VERT0/nettoyé |
| c214e089a0 |1FAIL/0ignored,0.00s : réservation synthétique abandonnée écartée,10USD apparaissent disponibles et1callback passe ; validation-fk_ti_1m |
| 179a6b39ee |6PASS/0ignored,4.33s : contrôle conservateur de l’abandon ajouté au banc, validation-2ep2ayiu VERT0/nettoyé |
| 5560e1f4e9 |6PASS/0ignored,4.17s : présentation lisible du film de budget et assertion DOM, validation-1o28alka VERT0/nettoyé |

L’abandon est simulé par un PID impossible dans une réservation de fixture ; aucun processus tiers n’est tué. La réservation originale est sauvegardée. La garde de banc refuse ensuite de relancer tant que son coût n’est pas réglé : UNKNOWN/0callback. Les règles produit de classement des réservations orphelines ne sont pas réécrites. Le cas corrompu conserve également son registre avant corruption et refuse la génération.

Le changement final concerne la restitution du témoin de budget. Le parcours A17 n’a pas été rejoué après les seules modifications de ce helper/restitution ; son contrôle sur06adaa est conservé. Pas de F8 complète ni d’atterrissage de ce nouveau lot revendiqués.

## Artefacts et reprise

R=`~/.cache/rag3weaver-build`, copies PC/tablette vérifiées taille/SHA, sans écrasement. SHA256 de proof-manifest.json :

| Dossier sous R | SHA256 |
|---|---|
| banc-daily-demo-red-20261202-dc3f6eba35 |81a43bb5c8686f1346d56cd56d3d551ce644902c4cc579a91a2e78ccb15789ca |
| banc-daily-demo-red2-20261202-535efc91db |67b4dd8e074131df327f32d97eec4da8400a80a7af37e841763d795f04c4687b |
| banc-daily-demo-green-20261202-3d1dfda33f |98c9b6ad3cbce9abd7e08210b3625b0165069b79adfaf9cc03fbece17292f807 |
| banc-daily-demo-green2-20261202-06adaa8018 |fa7c6f715390e32e117deacee9a5250826b1a29fe59d6153d113a56aba08fb68 |
| banc-daily-abandoned-red-20261202-c214e089a0 |ad1a52b86f29b97eab2380abde52dcd5d3916366539a0bac184f3ac3abe0c4a6 |
| banc-daily-demo-final-20261202-179a6b39ee |5b011131f728c4f3aaebf4702f5cab469d6cd5f8caa6736b3e220dfa7f306699 |
| banc-daily-demo-visible-20261203-5560e1f4e9 |5e214a7e94352870d8eeff6b1822b5ebb8acbea04bc76973e91d5215b818a0dc |

Dernier dossier :97fichiers/2 395 196octets, reçus de capture/sondes/JPEG/films, registre et prix synthétiques, outcomes par hôte, preuve globale daily-shared-cumulative/proof.json, processusB, refus corrompu/abandonné, journaux/scope/lib épinglée. Les homes jetables sont retirés ; les preuves et le registre persistent. Dérivé de vérification sur tablette, hors manifeste PC : identity-verification.json SHA25646a676190cfea0f29a19a6ae9861e77de7c90e57d4620b779a2883be616f3519.

Worktree tablette/PC inchangé : `~/git_workspaces/banc/02-12-2026-equipe-ide-deux-agents`, branche actuelle `banc/02-12-2026-cumul-quotidien`. Source qualifiée5560e1f4e9 ; target PC de session réutilisé. PosteCPU/32G et portée commune ; aucun GPU/service, secret ni hôte7991 touché.

Prochaine dépendance : raccord B2/provider d’Archi, puis contrôle du prévol de campagne réelle (destination durable commune, vrais tarifs et identités effectives). Le cumul synthétique est acquis ; le solde réel de campagne reste à établir lors de ce raccord. Aucun Vertex dans cette étape et aucun nouveau feu vert humain inventé pour la suite déjà autorisée.
