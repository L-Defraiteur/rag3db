# Pièce reçue, indice et lecture dans le même tour

## Verdict et transmission au Banc

Source exacte qualifiée : **125f672f325607de11d4fad8c312c9045b4a1f74**, branche `codex/ed-arrival-reader-union-04dec`, worktree PC `/home/lucied/git_workspaces/ed/04-12-2026-arrival-reader-union`, propre et SHA distant vérifié. **29/0/0** sur cette tête, portée finale VERT/code0/restes[]/nettoyé. Aucun fournisseur réel, paiement, service réseau, activation publique, déploiement ou dépôt en file.

Pour Banc : ce pin permet de reprendre sa preuve avec le récepteur opt-in et le worker installé. Le présent témoin prouve le parcours hôte scripté et le fil composé côté serveur ; il ne remplace ni son navigateur/capture, ni l'adoption spontanée par un vrai modèle, ni son oracle métier. Aucune valeur attendue n'est donnée au modèle scripté : il suit l'action du véritable indice puis compose sa réponse depuis les segments réellement rendus.

Ticket existant : [juger la concession réelle sans imposer le script](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md), toujours ouvert.

## Sources composées et propriété

Reprise depuis l'union 734b9ae120 (ED afb68ac644 et TTY d5072c1099). Les domaines Archi réception/Store/UI et TTY lecteur/probe/dispatch n'ont pas été réimplémentés. Audit mode/type/OID : workspace_documents.rs, backend.rs, code_tools.rs, docparsers (31 entrées) et Cargo.toml strictement identiques à d5072c1099e07c666fcab0b610fce9c73498bb70. L'entrée CP read_file_attachment_contract est conservée.

Au relevé de reprise, Archi était sans édition active ; TTY qualifiait sa matrice séparée. Le présent correctif porte uniquement la couture ED : ArrivalAdvice, glue chat, producteur pur et témoins. Aucun fichier réservé au parcours public de Banc modifié.

## Rouge conservé avant correction

- 15ff77e0ab : worker construit depuis docparsers source épinglée, rc0/5.54s ; garde du test refuse ensuite le sous-module codeparsers absent. Préflight ROUGE, pas rouge fonctionnel. Checkout exact du gitlink 82df8c08f833fb6fe4a1362dfba7c7288bc7c27f ; lock autonome créé par Cargo déplacé dans les preuves privées, pas publié.
- 1c8df81c85 : E0425 dans le nouveau témoin, import du type DaemonHost manquant. Seul cet import corrigé ; log conservé.
- **0d0bdedcc2 : vrai rouge 0/1/0 en 0.83s**, validation-9y90dknh étant le premier préflight distinct ; le scope du vrai rouge est celui enregistré sous red-v3. Reçu XLSX exact, offre effective contenant read_document, mais action de l'indice = backend_templates. Le modèle scripté s'arrête AVANT tout appel de lecture. Aucune cause déduite d'un rc seul : journey.json conserve le reçu et la génération.
- Correctif 6094d03f51 : même témoin vert 1/0/0/1.15s, vraie réponse du worker et refus hors source. Contrôle du fil publié ajouté ensuite dans 125f672f32 avant la qualification finale.

Tous les refus restent rouges dans leurs répertoires ; aucun ancien verdict réattribué.

## Couture corrigée

Au point existant avant génération, ArrivalAdvice reçoit la source d'appel obtenue par file_source_for_call(prepared) sous le contexte de l'hôte. Aucun getter brut ni accès disque de secours. La référence du Store est résolue en lecture seule ; la RootPolicy existante est vérifiée avant lecture. Pour lier un lecteur, les octets ouverts par ByteRead sur la source sélectionnée sont bornés, check_current est appelé avant/après, et leur SHA doit être celui de la référence reçue. Cette vérification est recomposée à chaque génération, pas mise en cache comme une autorisation.

Le contrat intrinsèque read_document doit être unique dans les options effectives. Son schéma et sa description sont vérifiés ; le seul ajout de schéma toléré est le paramètre facultatif search ajouté par l'enveloppe Agent. L'action utilise le contrat offert exact, un chemin relatif et le SHA courant. Le producteur accepte désormais read_document en plus de l'ancien binding describe_document. ToolChoice None et Function sont respectés. En absence de liaison sûre, seule la découverte réellement offerte reste possible ; aucun outil absent conseillé.

Le lecteur réel conserve sa propre garde et vérification de version lors de l'exécution. L'indice est éphémère, non persisté dans l'historique et ne crée aucun droit. Ni backend ni import de données requis pour la pièce workspace.

## Qualification exacte 125f672f32

| Contrôle | Joués / échecs / ignorés |
| --- | --- |
| Même tour : réception → indice → appel réel → refus extérieur → réponse assistant publiée → fil public composé | 1/0/0 |
| Adaptateur : choix effectifs, révocation réelle dans Agent, absence sans création, racines refusées, lecteur direct/collision/contrat remplacé/source différente | 5/0/0 |
| Arrivée réelle XLSX et texte à extension trompeuse | 2/0/0 |
| Frontière pure d'indice | 11/0/0 |
| Store et résolution des occurrences | 10/0/0 |
| **Total** | **29/0/0** |

Le nouveau contrôle direct exerce Auto, None, Function(read_document), Function(read_file), retrait du lecteur, doublon de nom, schéma remplacé et même chemin sur source au contenu différent. Le contrôle de révocation Agent utilise sa vraie boucle et un garde synthétique ; le parcours complet utilise les vrais outils de l'hôte. Ne pas confondre ces deux niveaux de preuve.

Le parcours reçoit réellement le XLSX synthétique de 1387 octets via data_base64. SHA `7d6df1746542d5302854748d7a95a134fb5027e984cdc36b6fa5be07839d36d9`. L'indice propose le chemin opaque reçu et le SHA ; read_document rend `attachment-witness-only`, repère `Cell {sheet: Synthetic, row: 0, col: 0}`. Le juge attend la publication effective du tour assistant, puis compose le même fil que GET /ide/teammate/thread : valeur et repère y sont présents. Aucun service HTTP n'a été lancé pour ce contrôle serveur. `../outside/sentinel.xlsx` est réellement appelé et refusé : chemin non relatif à la source/sans `..`.

Le worker **docparse** est effectivement disponible comme frère du binaire de tests dans le target ED. Construit par l'entrée Cargo gardée et utilisé par le vrai lecteur TTY, il n'est pas copié d'un autre target. Son SHA est contrôlé après qualification. timeout/prlimit et les bornes TTY sont inchangés. SDK2589 : quatre pins vérifiés avant/après ; aucune nouvelle attestation maps/GPU revendiquée.

## Preuves et limites

PC uniquement : `/home/lucied/.cache/rag3weaver-build/journaux-ed/arrival-reader-20261204-{red-v1,red-v2,red-v3,green-v1,green-v2}`. Manifest `/home/lucied/.cache/rag3weaver-build/journaux-ed/arrival-reader-20261204-proof-manifest.json` : **99 fichiers / 1346813 octets**, réhash sans écart, SHA256 **90f55f0ca318072ade47f8b98410b1b0b13948c5a34f6d882520ff44e0fd8495**. Les reçus de scope restent privés ; aucune copie tablette. Le log final green-v2 contient les cinq résultats ; journey.json contient aussi les tours publiés et le fil public. Audit protected-audit.json et worker.sha conservés.

Portée finale : validation-gamyo_6a, VERT0/nettoyé/restes[]. Les erreurs de montage ne sont pas incluses dans les 29 verts. Pas de F9, lib complète, preuve navigateur ni autres familles documentaires revendiqués. Pas d'adoption spontanée mesurée, modèle uniquement scripté. Récepteur opt-in privé inchangé (4096 octets, une pièce, mixte refusé, désactivé par défaut). Le fallback historique du sélecteur de source ne devient pas une preuve fail-closed entre vues divergentes. L1 et Usage restent séparés et en attente ; aucun déblocage indirect ni publication visiteur déduit.
