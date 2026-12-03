# Borner les rôles auxiliaires du profil concession

- **État** : ouvert — demandes hors profil refusées avant fabrique sur5279599f28
- **Famille** : produit
- **Gravité** : prévol réel incomplet, aucune dépense autorisée par le seul vert métier
- **Atteignable en service** : oui, sélection déclarée des modèles auxiliaires avant le tour
- **Touche rag3weaver** : oui, configuration du helper de démo et prévol des fabriques
- **Pour** : Banc avec TTY pour son helper partagé ; pas de changement runtime supposé
- **Signalé par** : Banc, revue des traces après première prise concession IDE verte

Parent : [capture concession](2026-12-03-filmer-la-concession-dans-le-fil-ide.md),
et ticket équipe2026-12-02-deux-agents-terminent-une-petite-tache-dans-l-ide.md.

## Faits acquis

Source5279599f28 : testIDE1/0/0 97,96s/Commoncs_h6t1s VERT sans reste.
Juge métier partagé27b7 vert, 19 retours parent, 20générations parent et14enfant.
Le registre synthétique unique compte34réservations et34settlements, aucun
engagement restant. Mais factory-events.json a DEUX refus resolved_before_factory
role=unassigned, model=google/gemini-3.1-flash-lite, même SHA source
2c9458fce59607f8ff65d2d88485bba130cb503bc79cb98d05685086e836deb7.
Ils précèdent la première génération parent. La garde refuse avant l'appel de
la fabrique nommée ; zéro modèle Gemini construit ou généré par ce montage.
run.log300 dit : at_turn_start, l'éclaireur n'a pas de modèle, named model is not
a pinned role ; le tour part sans lui. Le résultat métier vert n'efface pas cela.

Preuves PC : R/banc-concession-ide-20261203-5279599f28/{factory-events.json,
synthetic-ledger.json,run.log,inactive-before-capture.json}. R=~/.cache/rag3weaver-build.
Les clients réellement générés portent les identités exactes des deux doubles
locaux ; registre réel commun à vérifier avant/après, aucune tentative payante.

## Source et suite bornée

turn_start.rs scout_llm résout les modèles de la table at_turn_start.json ;
la table livrée demande small en mode blocking. Le helper n'épingle que
orchestrator et dealer-inspector. L'index de code prêt conditionne le scout ;
ne pas déduire du succès du lancement natif immédiat que ce troisième chemin
est absent d'une ouverture IDE plus tardive. La source et la trace soutiennent
le chemin auxiliaire ; pas de causalité historique supplémentaire inventée.

Qualifier d'abord un contrat CPU : résolution small de la vraie tâche incluse
dans les sources attendues, identité exacte du client avant génération, aucune
fabrique avant capture ; le cas actuel doit échouer avant correction. TTY porte
sa configuration/helper, Banc les enveloppes. Préférer une source auxiliaire
inerte explicitement déclarée et un double adapté au protocole scout, sans
réutiliser le modèle de construction à contresens. Pas d'alias permissif,
ni suppression de garde ou désactivation du scout pour faire disparaître le refus.
Conserver le refus initial. Pour le futur profil Vertex, résoudre et épingler
tous les rôles effectifs, même modèle/région autorisés et registre réel partagé,
monthly_cap/borne tentative/total jour disponibles ; aucun appel payé avant ce prévol.


5c25548a5a TTY qualifie4contratsCPU (24,25s/a34r4xn9) : source small dédiée,
client/protocole exacts, refus source inconnue/adresse altérée. Banc compose
89a0895e27 avec les mêmes scripts/oracle et prix synthétiques issus dynamiquement
des3sources. Prochaine prise exige zéro demande hors profil ET une génération
scout effective dans at_turn_start ; le seul client résolu ne suffira pas.
Les deux refus5279 restent historiques, aucun appel réel ne les rejoue.
