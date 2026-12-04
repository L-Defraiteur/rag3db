# Passation ED du 4 décembre — reprise Claude le 5 décembre

## État de pause

Pause demandée par Lucie : aucun nouveau travail produit, build, essai, appel payant, relance, déploiement ou dépôt en file. Cette passation est une sauvegarde documentaire, pas une autorisation de reprendre. Travail exclusivement sur luciepc ; ne rien recopier sur tablette. Aucun fichier ni worktree supprimé. Principal de Lucie intact.

Inventaire privé : `/home/lucied/.cache/rag3weaver-build/ed-pause-20261204/inventory.json`. Les 94 worktrees ED inventoriés sont propres ; aucun processus attribué par exe/cwd à ces worktrees ou au target ED dans ce relevé, aucune entrée /proc inconnue. Ce relevé n'est pas une garantie globale sur toute la machine. Plusieurs anciens worktrees sont détachés : absence de branche distante correspondante ne signifie pas un changement non sauvegardé. Ils sont conservés sans mutation. Aucun WIP non commité trouvé, aucun arrêt par signal nécessaire.

## Réalisé et qualifié depuis les précédents rapports

Le ticket parent utilisé reste `docs/banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md`. Ne pas créer de doublon.

1. Façade du backend créé : source `d5f6cf1392be3c7fbec136e499d440b5a4f4830a`, rapport 01 ; catalogue et lecture de déclaration dans le même pas. Qualification ciblée 19 verts et F9 9/9, sans preuve publique visiteur.
2. Découverte générique : source `9050af69c06864624125383f8a47d2cbd1201ee9`, rapport 02 ; backend_templates lit la source réellement utilisée par create_backend. 29 verts et F9 9/9 ; pas de catalogue statique parallèle.
3. Invocation déclarée autorisée : source `a7975e784db7b3d93fc1d229d3e762ae08255859`, rapport 03 ; invoke_created_tool reste une capacité de tâche, pas une permission visiteur. 33 verts et F9 9/9, sans élargir run_graph.
4. Exemple local route → lecture → vue : source `bad60a46b51702d2a7059923531d9781d048205b`, preuves `146413a780149670a875cecb778d2bc32573144b`, rapport 04. Rouge de découverte puis 3 verts CPU ; aucune publication réseau. Ticket site existant `docs/everything-declarative/tickets/2026-12-03-servir-un-site-depuis-un-backend-cree-par-les-agents.md` : permissions publiques et preuve navigateur restent distinctes et ouvertes.
5. Indice local de format puis raccord à l'arrivée : rapports 05 à 13. Les erreurs de montage (ToolDef non sérialisable, mauvais champ data au lieu de data_base64) et leurs preuves ont été conservées. Le rouge fonctionnel f275 montrait réception réelle et catalogue effectif mais aucun indice. Store readonly revu par Archi (accord `4b82d2c8e209e877c384c8b01f7627bd7efcf935`), puis raccord `c020bcef270cd10f1efc7f831bded9c75650c1e5` : 15 verts avant rouge de révocation réelle. Ce rouge ne doit pas être repeint.
6. Révocation corrigée par provenance dans Agent : source `afb68ac644de862f4d2c1ed7a6e070543d1a0879`, preuves `d4d35fcfa2efaa603f724d90809fbf66e11d8802`, rapport 14. Anciens outils dynamiques ne deviennent plus des ajouts explicites lors du refresh. Les vrais ajouts restent ; catalogue frais prioritaire en collision. Garde, Scope et comptage inchangés. Rouge replacement `70901119f0e76ea6491c85dee140ab9132fcff40` conservé. Qualification exacte : **69/0/0** (5 nouveaux provenance, 37 régressions Agent, révocation réelle 1, texte 1, XLSX 1, options/absence/racines 3, Store 10, indice pur 11). Aucun F9/global/NAV ni adoption par un vrai modèle revendiqué pour ce lot.

## Pins de reprise et WIP exact

Tous les cinq pins suivants ont été comparés à leur branche distante et sont propres :

| Worktree sous /home/lucied/git_workspaces/ed/ | Branche | HEAD poussé |
| --- | --- | --- |
| 04-12-2026-agent-catalog-provenance | codex/ed-agent-catalog-provenance-04dec | afb68ac644de862f4d2c1ed7a6e070543d1a0879 |
| 04-12-2026-agent-catalog-proofs | codex/ed-agent-catalog-proofs-04dec | d4d35fcfa2efaa603f724d90809fbf66e11d8802 |
| 04-12-2026-arrival-hint-hook | codex/ed-arrival-hint-hook-04dec | c020bcef270cd10f1efc7f831bded9c75650c1e5 |
| 04-12-2026-arrival-hint-hook-proofs | codex/ed-arrival-hint-hook-proofs-04dec | ccbc330b4b43d93db7423c3c929c8f3478bf5492 |
| 04-12-2026-arrival-reader-union | codex/ed-arrival-reader-union-04dec | 734b9ae120ae076738efd4d961d5226fe5a0d0cd |

**Dernière action avant pause :** composition sans conflit de afb avec lecteur TTY `d5072c1099e07c666fcab0b610fce9c73498bb70`, commit union 734 ci-dessus. Aucun nouveau témoin, build, worker ou test sur cette union. Ne transférer aucun vert des parents à l'union. Entrée Cargo CP read_file_attachment_contract préservée. Aucun changement après ce merge.

Le worker `/home/lucied/.cache/rag3weaver-build/target-ed-design-reader-env/debug/docparse` n'a pas été trouvé par le relevé de fichier. Ce n'est pas une exécution de available(). Son installation effective doit être vérifiée avant tout catalogue annoncé. Ne pas prendre le binaire/target d'une autre session.

## Première action utile après reprise explicitement autorisée

Relire ce rapport et les rapports 13/14 ; vérifier les verrous et le HEAD 734 sur PC. Préparer le témoin rouge de composition sur la même réception réelle : XLSX → indice depuis offre effective → appel réel read_document → valeur et cellule dans la réponse visible. Aucun résultat attendu injecté dans le contexte du modèle scripté. Contrôles de refus hors source et de retrait à conserver.

La couture actuelle d'indice suggère backend_templates ; elle ne sait pas encore lier read_document (producteur pur DirectRead limité à describe_document, ArrivalAdvice transmet direct=None). Cette limite est à prouver rouge avant correction, sans modifier en parallèle le lecteur TTY. Ne pas prétendre qu'un parseur disponible signifie un outil offert.

Le XLSX synthétique de réception est `extension/rag3weaver/tests/fixtures/attachment-reception/synthetic.xlsx`, 1387 octets, SHA256 `7d6df1746542d5302854748d7a95a134fb5027e984cdc36b6fa5be07839d36d9` ; feuille Synthetic, cellule A1 (row0/col0), texte attachment-witness-only. Le juge peut connaître ces repères, pas le prompt.

Lecteur TTY : workspace_documents::{available,definition,read}, outil read_document ; source capturée via file_source_for_call(prepared) sous CALL_VIEW sur le thread d'appel AVANT worker. Pas de getter brut ni secours disque. ByteRead CP optional, sonde TTY sur octets autorisés. Worker frère de l'exécutable, timeout/prlimit, pas de parseur complexe en processus. Source TTY séparément qualifiée pour XLSX + refus outside, **pas** autres familles agent/vues divergentes/F9. Le fallback hérité du sélecteur n'est pas une preuve fail-closed entre vues.

Le montage du worker et les essais futurs doivent passer par poste/confiner_validation, j8, plafond 32G, target propre à ED, premier nouveau rouge diagnostiqué. Ne pas lancer ces commandes pendant la pause.

## Preuves privées à conserver sur PC

- `/home/lucied/.cache/rag3weaver-build/journaux-ed/agent-catalog-provenance-20261204-red-v1`
- `/home/lucied/.cache/rag3weaver-build/journaux-ed/agent-catalog-provenance-20261204-green-v1` : 61 fichiers, manifeste SHA256 `3be73642c3b952a37c997db3666342da7560c32b0cf9d5bd928bddf2982d2579`, réhash 0 écart.
- `/home/lucied/.cache/rag3weaver-build/journaux-ed/arrival-hint-context-20261204-red-v1`, red-v2, red-v3 : montage puis vrai rouge d'arrivée, tous conservés.
- Les chemins détaillés des qualifications hook et route locale sont consignés dans les rapports 13 et 04 de leurs branches. Aucun journal brut, vidéo, donnée privée, target ou secret ajouté à cette passation Git.
- Target ED conservé : `/home/lucied/.cache/rag3weaver-build/target-ed-design-reader-env`, dernier relevé 8419332096 octets ; ne pas purger ni falsifier sa garde. SDK2589 et ses pins inchangés.

## Propriétés, limites et autres attentes

ED porte indice/Agent/provenance ; Archi réception/Store/UI (runtime récepteur figé 7efb068cd5, oracle 3aa5b508aa) ; TTY détection et lecteur/module/catalogue/dispatch délégués ; CP FileSource/read_file. Aucun verrou d'édition actif pris par ED à la pause ; les domaines des autres restent réservés. La réception demeure opt-in hôte privé, 4096 octets/une pièce/mixte refusé, désactivée par défaut. Pas de réglage public nouveau.

L1 et lecteur design restent **HOLD Usage** : Usage55e25 rendu, aucune intégration vérifiée ici. Source L1 3fc49f327a0cd85036db11a206bdd695db272084, worktree 03-12-2026-ide-english-l1 ; lecteur union 139390cd8254be77bba8ebd79bca30004f36a9ca, worktree 03-12-2026-design-reader-union-r3. Ne pas déposer Usage indirectement. Les archives documentaires intégrées ne débloquent pas le produit.

Outils généralistes antérieurs intégrés PR1239/d81e1f10aa6226a7dc5efdf0be03823046301a62, ticket clos PR1240 : pas de nouvelle implémentation du routage enfant. Site public, déploiement, droits, clés et fournisseur restent hors de cette reprise. Aucun dépôt en file effectué pour les lots du 4 décembre décrits ici.

Cette passation seule a été écrite pendant la sauvegarde. Aucun test/build/service relancé pour la produire ; seule vérification Git statique du diff et des SHA distants.
