# Terminaison du double alignée ; parcours catalogue clos par l'hôte

## Résultat et reprise

Code qualifié **231286a942**, branche `codex/banc-scripted-termination-04dec`,
worktree PC `/home/lucied/git_workspaces/banc/04-12-2026-scripted-termination`.

- Isolé rouge `f5d324108f` : **0/1/0, 0,01 s**, 4115/4096, aucun outil émis.
- Même témoin corrigé `231286a942` : **1/0/0, 0,01 s**, vrai step_done émis.
- Unique parcours natif complet, même source : **1/0/0, 10,24 s, rc0**.
- Juge métier existant : **VERT**, filtre, connue, inconnue, recherche,
  fiche naturelle, même backend. Rapprochement final : 44 vérifications vraies.

**Clôture scriptée API désormais acquise : le double émet step_done après la
fiche réelle, l'outil répond ok/succeeded et la boîte de l'hôte accepte succeeded.**
Le juge n'appelle jamais cet outil. Aucun vert de frontend, navigateur visiteur,
équipier persistant, résultat DeepSeek ou déploiement n'est déduit.

## Différence isolée sans supprimer d'historique

Le rouge historique du rapport12 reste intact : 6241/4096, puis absence de
step_done et arrêt après trois pas sans élément réussi. Il s'agissait du
MockLlm terminal interne au harnais, non d'une limite du modèle réel DeepSeek.

Le témoin reprend **les 61 tours persistés jusqu'à la réponse de fiche**, tous
conservés, pas les relances ultérieures qui n'existaient pas à cet instant.
Ce reçu n'avait pas conservé le préfixe système complet ; on ne le reconstruit
pas. Ses 4115 fragments du tokenizer de test dépassent déjà le défaut4096.
Le rouge isolé prouve le refus avant émission, pas une reproduction exacte des
6241 du prompt complet. Source capturée et historique ont le même SHA au rouge
et au vert ; la sérialisation des tours avant/après génération est égale.

Le double annonce déjà **32768**, dans son ModelSource et son CallbackLlm.
Une constante commune conserve ce contrat ; les mocks terminaux utilisent
`with_context_len(SCRIPTED_CONTEXT)` au lieu de leur défaut4096. Leurs tours et
options sont transmis tels quels : aucun filtrage ou résumé d'historique, aucun
appel step_done injecté par le juge. Cette correction est exclusivement test-only.
La politique produit, le plafond budgétaire, la durée, max_tokens, le profil
réel et les guardes restent inchangés.

## Clôture et métier effectivement reçus

Le parcours complet donne **6241 tokens de test, 62 tours**, au même endroit
que le refus historique ; pas d'historique retiré pour passer. Après la fiche,
le modèle local émet `call_local_818b300985afe7b1` / step_done. Le tour outil
répond `{"item":"","ok":true,"step":1,"succeeded":true}` ; événement boîte
`762ed5455a8c/concession:2`, kind step_done, succeeded=true. L'ordre fiche→appel
est vérifié dans le fil persistant, puis l'hôte termine. Aucun dépassement de
contexte ni arrêt « trois pas » dans ce nouveau parcours.

Projection/découverte publiques inchangées du rapport12 : backend_templates,
exemple notebook, déclaration et relecture de returnFields, hashsafe inchangé.
La requête reste « Je cherche une 430d xDrive Coupe », aucune recette ou référence
ajoutée au visiteur. invoke_created_tool appelle search_vo puis une seule fiche,
par la référence exacte effectivement reçue au premier rang, sur même backend
et vue courante. Aucun accès direct, lookup secondaire, version seule ou IDoracle.

Le juge recoupe VO-00001, **11300 TTC**, GAZ+ELEC HNR, Tours, au CSV indépendant
et au vrai reçu documentaire de la pièce : ligne API11, BMW/Hybride/11 300 €.
Cette annonce est hors filtre diesel et distincte de la 420d seconde. Les
conditions métier et droits du parcours sont les mêmes qu'au rouge précédent.
Les invocations sont gardées dans customer-proof.json avec leurs vrais call_id,
les arguments du transport, les réponses originales et les métadonnées cible/run.

**BM25 lexical uniquement**, deux résultats ; aucun dense, sparse ou reranking.
Avertissements conservés (séparateurs, mot court, similarité0,59 sous0,88).
Ce cas proche du libellé ne démontre ni interprétation générale d'intention ni
pertinence de reformulations éloignées. Le verdict du juge sur la délégation
reste NONOBSERVÉE dans son enveloppe (worker_runs non renseignés) ; aucune preuve
d'équipier persistant n'est fabriquée depuis les callbacks enfant de ce scénario.

## Comparaison des appels et limites

**30 → 31 appels racine** : le même ordre de 30 outils utiles, puis uniquement
le step_done émis et accepté. Aucun appel de recherche/fiche supplémentaire,
aucune sonde externe rejouée. Une seule clôture réussie dans la boîte, pas de
répétition de step_done. Le juge lit les reçus puis applique son comparateur.

Tous les changements de code depuis le rapport12 restent dans le module de test
concession_catalogue_search_tests.rs : extraction de la réponse terminale,
contexte du mock et assertions d'observation. Aucun changement de runtime,
interface parallèle, budget, politique ou délai. Ce vert n'exige pas de rejouer
une passe globale ou F9 ; aucun dépôt n'est demandé ni effectué.

## Preuves et conservation

Racines privées PC sous `/home/lucied/.cache/rag3weaver-build/` :

- `banc-scripted-terminal-red-20261204` : historique, erreur isolée, log/source ;
- `banc-scripted-terminal-green-20261204` : même historique, appel émis ;
- `banc-scripted-terminal-complete-20261204` : `terminal-acceptance.json`,
  `business-verdict.json`, `customer-proof.json`, `verdict.json`, réception
  complète et rapprochement, recettes, lib épinglée et manifeste commun.

Common : rouge validation-0f480bfg ; verts validation-8hsjk2p7 (isolé) et
validation-imucte43 (complet). Tous restes[], nettoyétrue.
Les 17 fichiers du manifeste du rouge rapport12 sont revérifiés sans changement.
Aucun ancien verdict, film ou coût réécrit. Zéro fournisseur payé, troisième
appel réel, hausse de plafond, déploiement, URL publique, pose ou dépôt en file.
Le ticket parent reste ouvert pour les jalons réels/visiteur distincts.
