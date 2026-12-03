# Capture prête avant appel — preuve indépendante sans fournisseur réel

**Garde qualifiée sur faux modèles, source466e431fc2 :5PASS/0FAIL/0ignored,2.46s**, Common validation-2356ubq9 VERT0/restes[]/nettoyétrue. Les refus n’atteignent jamais le CallbackLlm : compteur0. Le cas admis garde un film avec l’image « no model called » puis le véritable retour du faux modèle affiché. Aucun appel payant ni identifiant consulté.

Suite indépendante du [ticket existant](../tickets/2026-12-02-deux-agents-terminent-une-petite-tache-dans-l-ide.md). La preuve094d à deux reste acquise. Cette garde ne qualifie ni B2 ni le budget cumulé du futur hôte Vertex.

## Frontière d’admission

`navigateur.rs::prepare_model_capture` exige un film actif, attend une première image (5s au plus), puis teste réellement l’encodage de cette image. `browser_film.rs` écrit désormais les JPEG dans `frames-*` sous le dossier de preuves ; les images ne disparaissent plus avec un TempDir ou un assemblage raté. La sonde ffmpeg est bornée à10s ; absence d’exécutable, échec ou absence de fichier encodé refusent le départ. Ce n’est pas un simple `ffmpeg --version`.

Après synchronisation des fichiers, un reçu `capture-ready.json` garde l’image, la sonde encodée, leurs empreintes BLAKE3 et `ready_at_ns`. `CaptureGate::protect` enveloppe un `Arc<dyn Llm>` : avant chaque `generate`, il vérifie les fichiers et le reçu, écrit/synchronise `model-admissions.jsonl`, puis seulement appelle le modèle enveloppé. Les trois admissions du témoin sont strictement postérieures au reçu. Erreurs d’écriture/capture signalées et arrêt/remplacement du film invalident la garde ; reçu disparu ou altéré empêche les nouveaux appels. Première cause conservée.

Le mode préparé pour les modèles ne purge pas ses preuves. Garder un dossier neuf par tentative. Les images, journaux d’encodeur, reçus, films et erreurs restent disponibles, même si la préparation refuse. Les films optionnels historiques conservent leur comportement de rétention ; aucune ancienne preuve de campagne n’a été supprimée ici.

Pour le futur montage réel, créer le film et partager sa garde avec **toutes** les fabriques de modèles (parent, enfant, auxiliaires), puis appeler prepare_model_capture avant lancement de tâche. La garde des modèles nommés peut se composer par `with_modele_nomme`, celle du chat par sa fabrique ChatModel : aucune modification d’agent_adapters.rs nécessaire à cette brique. Les trois objets protégés du témoin sont des faux modèles indépendants ; ce n’est pas une preuve du raccordement de toutes les fabriques d’un hôte Vertex. Un modèle non enveloppé n’est pas protégé par cette primitive. La garde prouve l’admission et traite les pertes signalées ; elle ne prétend pas annuler un appel déjà parti ni prouver à elle seule une surveillance continue de chaque frame pendant une requête bloquante.

## Rouge, verts et vérifications visuelles

| Source / passe | Résultat observé |
|---|---|
| 29133c1edb |1FAIL/0ignored,0.67s : aucun JPEG durable avant appel, bien qu’un film puisse être assemblé après coup ; validation-lcuxi24f rouge conservée |
| 4a6309e890 / capture |5PASS/0ignored,2.73s : garde prête, capture absente/stockage refusé, pas d’image, encodeur manquant/échec/sans sortie, reçu perdu, arrêt du film |
| 4a6309e890 / compatibilité |film historique1PASS/0ignored,1.89s ; vrai parcours IDE à deux1PASS/0ignored,17.78s ; validation-jsc4ptfq VERT0/restes[]/nettoyétrue |
| 466e431fc2 / capture finale |5PASS/0ignored,2.46s ; attente bornée d’une deuxième image après retour pour que le film montre aussi le résultat ; validation-2356ubq9 VERT0/restes[]/nettoyétrue |
| 466e431fc2 / corps modèle hors réseau |5PASS/0ignored,0.01s : tests existants model_source::tests::request_extras, sans transport/authentification ; validation-tu2g3ws7 VERT0/restes[]/nettoyétrue |

Le premier clip vert4a630 ne contenait qu’une frame avant appel : l’inspection de sa fiche a révélé cette limite. La source466e attend la capture du retour ; son film final a2frames/1.2s. Première et dernière images relues : page du témoin sans modèle appelé, puis « A17 — scripted capture witness ». Trois invocations locales ont été admises ; aucune nouvelle invocation après l’arrêt. Pour chaque branche refusée, zéro invocation de la fonction du faux modèle.

Un premier lanceur temporaire final-466e avait été tronqué avant la ligne Cargo : il n’a joué aucun test. Son verdict de superviseur ne vaut pas vert de témoin ; preuves conservées séparément. Le lanceur final2 conserve et vérifie explicitement la ligne Cargo. Les tests de compatibilité n’ont pas été répétés après le seul ajout de l’attente de frame et de son compteur de lecture.

## Contrat modèle et ancienne garde retrouvés hors secrets

Recette retrouvée sur la tablette : `~/essai-petites-mains/passe-filet-g.sh` et `tirage6.sh`, simple lecture, aucun lanceur exécuté. Contrat exact :

- modèle Vertex MaaS `deepseek-ai/deepseek-v4.1-flash-maas`, nom local `deepseek-v4.1-flash` ;
- `reasoning=medium`, champ `reasoning_effort`, `request_extras=[]` ; pas d’extensions Google pour ce modèle ;
- chemin absolu des identifiants fourni au client avant le HOME isolé ; contenu du JSON jamais lu, copié ni affiché.

Le source actuel model_source::configure_client et ses cinq tests hors réseau confirment les contrats d’extensions et du champ de raisonnement. Les tests construisent seulement les corps de requête ; aucun POST ni demande de jeton. L’identifiant précédemment marqué inconnu dans le prévol06 est donc retrouvé, sans appel de smoke.

L’ancienne garde de tirage6.sh scrutait les coûts toutes les2s : elle acceptait le slug principal et `google/gemini-3.1-flash-lite` pour les petits rôles, exigeait le principal dans les8premiers appels payés, sinon demandait l’arrêt de son hôte isolé. Le classificateur Python exact extrait du script a été joué sur4registres synthétiques : principal→main ; auxiliaire seul avant8→wait ; auxiliaire seul à8→nomain ; autre modèle→bad. Aucun script hôte ni curl exécuté.

C’est un contrôle après appel, pas une preuve de l’identité avant paiement ni d’une attribution enfant→parent. Ne pas importer aveuglément son autorisation Flash-Lite dans la nouvelle table des rôles : déclarer explicitement les modèles attendus de chaque rôle et vérifier les sources résolues avant génération. Les anciens plafonds0.47/2/3USD et restes de campagne ne sont pas le budget courant10USD/jour. Ne pas reprendre son repli de coût inconnu à0.

## Archives et reprise

Sous `~/.cache/rag3weaver-build/`, copies PC/tablette vérifiées en taille/SHA, fichiers locaux copiés sans écrasement :

| Dossier | Manifestes SHA256 |
|---|---|
| banc-capture-ready-red-20261202-29133c1edb (6fichiers) |400858f68916de532ca8a71e01c8815aec6ce664c415369b8523e923eac0bc38 |
| banc-capture-ready-green-20261202-4a6309e890 (350fichiers,13 449 149octets) |9d656caf51d2d13ba40da8a7cd8930bfea7b27910f971c58b8e493d648a60911 |
| banc-capture-ready-final2-20261202-466e431fc2 (47fichiers,1 281 068octets) |df0a889a1d1293b723b3ed264618bfae36ce47301cb46c9a0f45691e83d2f4e2 |
| banc-model-body-offline-20261202-466e431fc2 |125a6356c288fd30901fd58792cb89cf248d2d2d420fbb108e9a3f96dba9e0cb |
| banc-capture-ready-final-20261202-466e431fc2 (lanceur sans Cargo, non qualifiant) |2dc7f0219e5c9ed354cba94edf62f5240a316b71c63af1c856db4b4c7170b564 |

Chaque SHA porte sur proof-manifest.json. Films, images brutes, reçus et journaux de refus sont dans capture/. Film final : `capture/ready/2026-12-02-225303-capture_before_a_scripted_call-466e431fc2.webm`. Registres synthétiques et empreintes des recettes relues : tablette seulement `banc-capture-model-contract-20261202-466e431fc2/contract.json`, SHA2562874898a9ba8abc5a0b78461e6421a458dbf1d8a82a75382b893b46c94296d97.

Worktree et branche : `~/git_workspaces/banc/02-12-2026-equipe-ide-deux-agents`, `banc/02-12-2026-equipe-ide-deux-agents`. Source qualifiée466e431fc2, même target de session PC. Qualifications ciblées seulement : pas de nouvelle F8 complète ni d’atterrissage revendiqué. Aucun service ni GPU utilisé/modifié.

Archi prépare désormais B2 indépendant, contrat publié9eac0b3feb, non qualifié à son annonce ; raccordement réel, délai physique et daily cap restent distincts. Après cette brique : composer les gardes avec toutes les fabriques du montage réel, obtenir les preuves B2 et du cumul10USD/jour, vérifier modèle attendu et prévol complet. Aucun appel réel tant que cela manque ; aucune nouvelle permission de Lucie à demander quand c’est prêt.

## Suite raccordée sur doubles locaux

Le [rapport08](08-fabriques-gardees-dans-le-parcours-ide.md) qualifie surfd06aa1219 le raccord de cette garde aux deux fabriques, avec contrôle des identités résolues et parcours IDE complet A17 filmé. Les réserves de ce rapport sur le raccord restant à faire sont ainsi levées pour ce montage de doubles locaux. B2/provider et cumul quotidien demeurent non qualifiés avant Vertex.
