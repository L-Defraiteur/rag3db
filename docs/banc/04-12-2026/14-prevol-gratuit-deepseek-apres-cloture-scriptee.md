# Prévol gratuit après le parcours scripté : pas de troisième essai

## Verdict et source prévue

**BLOQUÉ pour un nouveau payé. Aucun modèle, scénario, build ou test rejoué.**
Lecture source/recettes/reçus, comptage Ledger en décimal et inspection du film
historique seulement, sur luciepc. Aucun registre, prix, ouverture ou marqueur
modifié ; aucun secret/JSON d'identifiants ni tablette inspecté.

Composition candidate effectivement disponible : code `231286a942`, documentation
`98b71517f40a53bad59cbea9a9577ac63ff20aeb`. C'est celle du rapport13, pas une
branche future supposée fusionnée. L'assemblage réel `prepare` conserve Sources
Vertex par rôle, fabrique gardée, modèle exact, Ledger partagé explicite et
capture autour de la liaison paresseuse. Aucun nouveau lanceur payé implémenté.

**Premier blocage de préparation :** `OPENING` pointe encore vers
`banc-a17-vertex-20261203-02-fcf3a332a3/banc-opening.json`, empreinte vérifiée,
jour `2026-12-03`. Relevé PC au `2026-12-04` UTC ; `from_banc_declaration` exige
le jour Ledger courant et refuse ce décalage. Ne pas changer une date historique
ou supposer une ouverture du nouveau jour. Porteur du raccord documentaire du
jour : **Banc, coordonné C7**, sans nouvel audit global ou console à inventer.

Deux autres écarts concrets du futur lancement :

- Les seules entrées payées existantes sont first/second, toutes deux protégées
  par leurs marqueurs déjà présents. Elles ne sont pas des entrées pour un
  troisième essai ; aucun marqueur à effacer ou réutiliser.
- Le collecteur réel `concession_attempt` n'accepte encore que
  `assert_eq!(tool,"run_graph")` dans customer-plan et appelle ce nom sur la cible.
  Le rapport09 a montré le refus de cette voie pour la recherche ; la voie
  qualifiée est maintenant invoke_created_tool sous l'autorité de la tâche.
  **Le juge métier est compatible, son collecteur réel reste à raccorder**.
  Porteur Banc ; ne pas contourner en appelant directement le backend ni modifier
  run_graph. Ce n'est pas une nouvelle dépendance à ED.

## Registre réel, jour UTC et plafonds

Registre unique commun aux hôtes payés :
`/home/lucied/.local/state/rag3weaver/demo-campaign/usage/2026-12.jsonl`.
46 lignes, **23 réservations/règlements appariés**, aucune ligne illisible,
non tarifée, humaine ou sans identité agent/session/run. Aucune réserve orpheline
éliminée : chaque réservation possède son règlement. Relecture finale mêmes
SHA du registre et de prices.json, aucun changement pendant l'observation.

| Hôte logique / lancement payé recensé | Appels réglés | USD |
|---|---:|---:|
| A17, orchestrateur + analyste, même session | 6 | 0.00953016 |
| Concession1 | 10 | 0.03420102 |
| Concession2, scouts compris | 7 | 0.01385112 |
| **Décembre réglé** | **23** | **0.05758230** |
| Réserves actuellement ouvertes | 0 | 0 |
| **Marge mensuelle effective** | | **0.04241770** |

Tous ces événements portent **2026-12-03 au sens Ledger UTC**. Le second finit
après minuit Paris mais avant minuit UTC : aucun décompte réinitialisé à minuit
Paris. Aucun événement du4UTC dans ce registre. Daily_cap configuré10, mais
l'ouverture pointée n'atteste pas ce nouveau jour ; «0 dépensé aujourd'hui» ne
transforme pas ce prévol en autorité d'admission. La marge mensuelle reste due :
**monthly_cap0.10 couvre la campagne, pas un nouveau crédit0.10 par hôte/essai**.
Le plafond0.10/essai est une borne supérieure, actuellement moins large que ce
que permet le mois, même si les autres gardes étaient satisfaites.

Couverture bornée à nos lancements payés A17/concession1/concession2 et leur
Ledger commun, avec les identités réelles conservées dans budget-observation.json.
Pas de nouvel audit externe/global ; les doubles de tests ne sont pas comptés
comme des dépenses Vertex ni leurs tarifs synthétiques comme les tarifs réels.

Tarifs locaux actuels, inchangés, USD par million : input/cache-write0.30,
cache-read0.03, output1.20, aucun palier ; provider Vertex et slug
`deepseek-ai/deepseek-v4.1-flash-maas`. Les 23 règlements sont recalculés à ces
rates. `free_private_hosts=false`, daily10, monthly0.10. Aucun prix ou coût retiré.

## Ce qui change — et ne change pas — face au refus de réservation

Reçu historique calibré du rapport02, conservé sans rejeu : au refus,
réglé0.05541870 + scout en vol0.00561090 + prochain appel0.04050750 =
**0.10153710**, au-dessus du mois0.10. Après le règlement du scout, total réglé
0.05758230 ; le même candidat donnerait0.09808980, arithmétiquement sous0.10.
Le scout en vol restait immobilisé jusqu'au settle ; aucun retour anticipé de
réserve n'est déduit de son attente20s ou du timeout de l'orchestrateur.

Aujourd'hui il n'y a pas de réserve en vol. **Un nouveau scout n'est pas gratuit** :
au solde actuel, le même candidat et une NOUVELLE réserve scout de la borne
historique0.00561090 projetteraient **0.10370070**, dépassement0.00370070.
C'est un scénario arithmétique explicite, pas la borne mesurée d'un prochain scout.
Sa source, son response_format et les entrées futures devront être réellement
bornés ; l'absence de réserve aujourd'hui ne prouve pas l'admission de tout le parcours.

La garde input_bound n'a pas changé : Debug UTF-8 des turns/tools/format en
borne, sortie max_tokens complète sous B2, pas coût final observé ni cache présumé.
Le candidat historique était input102257/output8192. Les fonctions de budget,
réserve unique Metered/Scope et délai n'ont pas été changées par la terminaison
locale du mock. Réduire les détours est une hypothèse de chemin, pas un crédit
budgétaire acquis ; aucun prochain appel réel n'est calibré ou réservé ici.

## Capacités visibles et hypothèse utile

Sur les reçus de la composition candidate : **42 outils initiaux contre41** au
second essai, aucun supprimé. Ajout backend_templates ; seule description changée
parmi les anciens : create_backend. Les contrats publics permettent de trouver
le gabarit/lecteurs et returnFields sans code source. Après construction/livraison,
invoke_created_tool offre réellement les couples autorisés catalogue_vo,
fiche_vo et search_vo du backend créé. Ce sont les capacités du même hôte dont
prepare réel remplace les factories par les Sources exactes gardées ; aucun
nouveau tour de modèle réel n'a vérifié sa découverte volontaire.

Le modèle aurait une autre possibilité que l'impasse Python/openpyxl : consulter
les contrats génériques et lire les pièces par le produit, projeter l'identité
et invoquer ses lectures déclarées. Ce sont des possibilités désormais exercées
par le double ; pas une recette ajoutée au prompt ni une garantie que DeepSeek
les choisira, pas une attribution rétrospective de son ancien choix Python.

Le catalogue **n'est pas allégé** : JSON compact initial52516octets, puis68972
pour48outils avec opérations déclarées (invoke_created_tool9133octets à ce point).
Ces tailles ne sont PAS la borne Debug native. Les nouveaux outils peuvent
raccourcir les détours mais ajoutent du poids fixe ; aucune économie de réserve
ni admissibilité du prochain input ne se déduit de ce seul vert scripté.

## Juge indépendant et capture

Le cœur `concession_oracle.judge` ne contraint ni ordre, ni nombre d'étapes ni
outil d'implémentation ; ses contrôles existants «correct without detour» et
«order/unrelated steps» couvrent la variante courte, sans être rejoués ici.
Le rapport13 fournit les six contrôles métier verts sur vrais reçus. La clôture
positionnelle du helper TTY reste un juge de scénario scripté, **pas** le juge
à imposer au réel. Le raccord de collecte invoke_created_tool mentionné plus
haut manque encore pour de nouvelles sondes réelles de recherche/fiche.

Capture : la source garde l'ordre cadre/encodeur validés avant clic et génération,
source exacte par rôle vérifiée avant client, aucune génération sans CaptureGate.
Le reçu HD gratuit du second prévol est relu, son export inspecté par ffprobe :
1920×1080 natifs,25fps,2.24s, provider_constructions0. Le binaire navigateur et
le tokenizer publics sont lisibles sur PC ; ffmpeg/libvpx sont présents.
**Aucune capture fraîche n'est armée aujourd'hui.** Cela ne prouve ni frame durable
courante ni cadrage actif avant un futur fournisseur ; ne pas annoncer un GO
capture depuis un ancien film. Pas de nouveau navigateur/scénario lancé tant
que le prévol réel a ses autres blocages.

Contrat modèle source inchangé : DeepSeek v4.1-flash Maas / Vertex / global /
medium / without_retry ; pas de fournisseur de repli, Sources exactes par rôle,
Ledger commun, Scope parent/enfant et une seule réservation Metered. Aucun JSON
ADC ni même ses métadonnées n'est lu ici ; la recette doit toujours résoudre son
pointeur absolu avant HOME privé, comme les deux assets publics.

## Visiteur et équipier : jalons distincts

Visiteur : réutiliser le ticket ED
`docs/everything-declarative/tickets/2026-12-03-servir-un-site-depuis-un-backend-cree-par-les-agents.md`
(commit77aa864f94). Le dernier vert est une API de tâche, pas un site livré :
liaisons/routes publiques déclarées, navigateur neuf sans jeton admin,
recherche→filtre→fiche et mutation du stock visible au rechargement manquent.
GET /public/search du site-docs et POST /call protégé ne prouvent pas des routes
libres sur le backend concession créé. Aucun déploiement n'est demandé ici.

Équipier : scripté AgentTurn/construction/correction connu dans ses bornes ;
délégation choisie spontanément dans la concession réelle et enfant Ruche
persistant restent non acquis. Le juge métier worker_runs[] ne qualifie pas
cette dimension. streams_events=true du profil réel et les preuves live antérieures
ne remplacent pas un film lisible sur cette composition et ses rôles réellement
lancés ; trace parent/enfant, auteur, action et retour restent à observer séparément.

## Preuves et suite utile

Dossier privé PC :
`/home/lucied/.cache/rag3weaver-build/banc-concession-next-preflight-ro-20261204` :
`preflight-verdict.json`, `budget-observation.json`, `check.py`, `check.log`, `rc`,
manifeste. Contrôle de lecture rc0 signifie **constat des blocages**, pas prévol
vert. Aucun troisième appel payé, aucun nouveau fournisseur, scénario ou test,
aucune écriture du Ledger ni ouverture, aucun retrait de marqueur, dépôt ou pose.

Suite gratuite utile sous Banc/C7 : préparer une entrée distincte et une couverture
UTC cohérente sans réécrire l'histoire ; raccorder le collecteur au contrat de
lecture effectivement qualifié ; puis seulement mesurer l'admission avec tous
les appels concurrents et armer une capture fraîche avant tout fournisseur.
Ce rapport n'exécute ni n'autorise cette troisième tentative.
