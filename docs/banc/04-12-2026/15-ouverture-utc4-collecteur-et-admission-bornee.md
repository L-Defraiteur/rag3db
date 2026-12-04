# Ouverture UTC4, collecteur de tâche et admission bornée

## Résultat

Code qualifié **22bc2faed7**, branche `codex/banc-collector-day4-04dec`, worktree
PC `/home/lucied/git_workspaces/banc/04-12-2026-collector-day4`.
Collecteur : rouge causal `8ac14188c9`, **0/1/0, 23,79 s**, puis correctif
**1/0/0, 16,53 s**, aucun ignoré. Juge métier collecteur **VERT**, six contrôles.
26 contrôles de rapprochement financier/provenance/autorité vrais, sans nouvelle
exécution après le vert. Aucun nouveau rouge fonctionnel inexpliqué.

**Ouverture du4 préparée et validée ; collecteur recherche→fiche via la tâche
qualifié. Une admission initiale scout compris est plausible dans la marge,
mais l'ancien historique gonflé ne tient pas. Aucun troisième payé lancé.**

## Ouverture UTC du4 — artefact séparé et couverture bornée

Fichier privé PC :
`/home/lucied/.cache/rag3weaver-build/banc-opening-utc-20261204/banc-opening.json`.
SHA256 **b6148c5c358c02418a528bbe09af157da916cba8919269d0fbf88c4dc1aa2f04**,
compagnon `banc-opening.sha256`. Règle Lucie10USD/jour et mandat C7 de cette
reprise inscrits dans la provenance, pas d'autorité globale inventée.

La fenêtre de couverture est UTC4 depuis00h jusqu'au relevé : nos seuls appels
de démonstration coordonnés par Banc surPC, sous la règle du registre unique.
46 lignes/23 appels de ce registre, tous UTC3 et tous réglés ; zéro événement
payant propre UTC4, zéro réserve en cours. Les hôtes de tests doubles gratuits
ne sont pas des appels tarifés. Les voies externes sont explicitement NOT_CERTIFIED.
`our_launches_complete` s'applique à ce périmètre payant fermé par la règle,
pas à une reconstitution générale de toutes les commandes du compte.

Le vrai `Campaign::from_banc_declaration` puis `state` acceptent l'artefact :
jour2026-12-04, ouverture spent0/held0, allowance10. Charges **mensuelles**
0.05758230 conservées, monthly_cap0.10, marge0.04241770, prix inchangés.
Ce zéro du nouveau jour n'efface pas celles du3. Le Ledger commun et les prix
sont revérifiés SHA avant/après, aucune écriture de coût, réserve ou règlement.
Les nouvelles réserves concurrentes resteraient lues par les gardes atomiques ;
zéro observé au relevé n'est pas une promesse pour un appel futur.

L'ouverture historique UTC3 est revérifiée contre son empreinte et reste en
place. Les deux marqueurs payés existent toujours. L'artefact du4 est séparé,
validé dans cette qualification, **pas branché automatiquement sur une nouvelle
entrée payée** ; les lanceurs historiques n'ont pas été réutilisés ou repointés.
Aucun accès console/clé/JSON ADC/tablette ni nouvel audit global.

## Collecteur réel — rouge, raccord et autorité

Le consommateur `concession_attempt` appelle désormais la même fonction
`collect_probe` que le témoin. La branche run_graph-only a d'abord été extraite
sans l'élargir et vue rouge sur la requête invoke_created_tool. L'ouverture du4
et la création d'un backend par une autre tâche avaient déjà réussi avant ce
refus causal, sauvegardés séparément. Premier refus antérieur de compilation
`cd35d133cc`, E0597 sur une expression temporaire de boîte, conservé ; correction
de durée de vie seule `8ac14188c9`, avant tout parcours natif rouge.

Le raccord invoke_created_tool monte **Etanche de la tâche d'origine**, ses
définitions réelles, sa boîte et son bus, puis passe par ToolBox.call_with et
le dispatcher existant. Il n'appelle pas directement le backend cible, n'ajoute
aucun outil produit/autorité et ne reprend pas une identité du plan comme preuve.
Les métadonnées produit de cible/opération sont comparées à la requête revue.
Le helper ajouté est cfg(test) du banc ; ce n'est pas une interface parallèle ED.

Le collecteur reçoit le rendu Markdown original, décode strictement ses champs
projetés suivant l'identité déclarée indiquée par le plan, garde corps/contrat/
arguments/métadonnées et donne la vue décodée au juge existant. Le plan du juge
reste hors portée de l'agent. L'outil ne reçoit aucun champ de plan supplémentaire.

Preuves du vert :

- recherche `atelier-vo/search_vo`, query inchangée « Je cherche une 430d xDrive Coupe » ;
- la référence exacte du premier résultat est utilisée pour une seule fiche,
  sans version seule, stock du juge ou accès de secours ; même backend et parent
  de revue, vrais runID distincts ;
- backend étranger **réellement créé par une autre tâche** : refus explicite
  `invocation refusée : backend non créé par cette tâche`. Le reçu garde
  backend_id=null, pas une cible inventée pour un appel non exécuté ;
- branche run_graph conservée et témoin d'une fiche par son graphe nommé vert,
  sous la revue read-only existante. Aucune modification de run_graph/sa politique.

Le juge reprend filtre/fiches des vrais reçus du même parcours ; il remplace
seulement les deux observations naturelles par celles du collecteur. Six
contrôles verts, sans nombre d'étapes imposé. Les actes nécessaires à la
qualification sont distingués : recherche+fiche, négatif étranger, lecture
legacy, et création étrangère de préparation. Ce ne sont pas cinq étapes
supplémentaires à imposer à un agent qui résout sa tâche.

## Admission native gratuite, scout compris

La nouvelle ouverture laisse le mois à **0.05758230 réglé, held0**, marge
**0.04241770**. Tarifs réels inchangés USD/million : input0.30/cache-write0.30,
cache-read0.03/output1.20, aucun palier. Scope/maximum de sortie réels conservés :
8192 pour la racine ; 4096 pour la borne scout historique choisie ici.

Question discriminante sans fournisseur : rétablir les Turn du vrai2eessai,
remplacer seulement leur catalogue par celui effectivement offert aujourd'hui,
mesurer les trois Debug UTF-8 natifs de input_bound, et demander au vrai
`Ledger::check` si **racine+scout simultanés** passeraient. Aucune réservation
écrite, registre inchangé. Le scout prend sa borne réellement réservée historique
input2319/output4096 ; ce n'est ni un futur scout certifié ni une réserve gratuite.
Le tarif linéaire vérifié permet d'additionner leurs Tokens pour le contrôle.
`Ok(false)` signifie admis et payant, pas refusé/libéré.

| Cas mesuré contrefactuel | Root input / output | Root USD | Scout USD | Mois projeté | Garde |
|---|---:|---:|---:|---:|---|
| Premier input réel + catalogue initial42 actuel | 76690 /8192 |0.03283740|0.00561090|**0.09603060**|admet|
| Ancien historique refusé + catalogue livré48 actuel |121954 /8192|0.04641660|0.00561090|**0.10960980**|refuse|

Premier cas : marge résiduelle pire-borne0.00396940. Second : excès0.00960980 ;
la racine seule0.04641660 dépasserait déjà la marge mensuelle actuelle, avant
nouveaux règlements ou réserves. Les nouveaux outils ne rendent donc pas
l'ancien détour économiquement admissible. Aucun ancien coût/réserve/argument
n'a été retiré pour obtenir ce constat.

**Conclusion bornée : une entrée réaliste mesurée peut être admise scout compris,
pas un parcours complet garanti.** Ce sont des historiques réels figés avec des
schémas actuels, pas l'entrée d'un fournisseur encore non construit sur un
nouvel hôte. Son propre scout, ses sorties/règlements et son choix de chemin
restent inconnus ; la marge doit être recalculée par la garde avant chaque appel.
Un parcours court correct est accepté par le juge ; sa découverte volontaire
par DeepSeek et son coût complet ne sont pas prouvés par ces deux cas.

## Conservation, état et pièces

Aucun nouveau payé/entrée payée, aucun retrait de marqueur, hausse de budget,
prix ou délai, aucun déploiement/dépôt. L'ancien film n'arme pas une capture
fraîche : **capture fraîche NOT_ARMED**, aucun vert UI/navigateur visiteur déduit.
L'appelant d'une future tentative devra fournir explicitement la bonne ouverture,
une nouvelle identité d'essai autorisée et toutes les gardes, sans rejouer les anciennes.

Sous `/home/lucied/.cache/rag3weaver-build/` :
`banc-opening-utc-20261204` (artefact borné),
`banc-collector-red-20261204` (compilation),
`banc-collector-red-native-20261204` (rouge causal),
`banc-collector-green-20261204` (qualification, `verdict.json`, opening-validation,
collector-proof/business-verdict, refus étranger, legacy, admission-review,
rapprochement et manifeste commun).

Common : rouge validation-9btsek0a ; vert validation-nt6qo04y. Restes[], nettoyétrue.
Le premier refus compilation validation-_k43buvc est également conservé.
Les cinq pièces du prévol14, le registre commun, prix, ouverture du3 et marqueurs
sont revérifiés sans changement. Prochain état : collecteur et ouverture séparée
qualifiés ; pas de GO payé global ni de capture/visiteur fraîche.
