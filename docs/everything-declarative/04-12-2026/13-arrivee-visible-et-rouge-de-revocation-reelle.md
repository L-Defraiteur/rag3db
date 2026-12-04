# Arrivée visible, révocation réelle rouge

Même [ticket](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md).
Source **c020bcef270cd10f1efc7f831bded9c75650c1e5**, branche codex/ed-arrival-hint-hook-04dec,
PC ed/04-12-2026-arrival-hint-hook. **Lot ROUGE**, pas de dépôt ou qualification globale.

## Delta et revue préalable

Patch readonly0ce appliqué exactement après revue Archi, accord consigné4b82d2c8e2.
Même Store : locate sans création, ReadOnlyStore sans put/rollback, open_readonly
exige répertoires existants ; résolution unique rend Reference validée + octets.
Scope/handle/nom/path/bornes/liens/taille/hash préservés. Ni second store ni FileSource
ou accès disque de secours. La référence validée n'est pas reprise aveuglément du reçu.

Le modèle du pas est enveloppé par ArrivalAdvice APRÈS la réécriture, avant le modèle
réel, sur les mêmes GenOptions que generate reçoit. Source/workspace/borne viennent
de la tâche hôte ; politique read_files déclarée, read_file encore présent dans les
options et RootPolicy existante sur le sous-arbre pieces sont requis avant lecture.
Cette condition est conservative pour une autorisation ne couvrant qu'un sous-chemin.
Rien n'est créé lorsque racines/index/source manquent. La sonde TTY22cc porte sur les
octets validés par le Store. Aucun parser complet, import/backend ou outil TTY nouveau.

Conseil obtenu du producteur3bf ; aucune liaison de lecteur workspace présumée.
Seule découverte backend_templates effectivement offerte peut être proposée ici.
None supprime l'avis ; Function limite l'action à ce nom ; Auto/Required gardent les
options fournies. Avis joint à une copie éphémère des turns, jamais à l'historique ou
à l'état de réécriture. Même adaptateur initial/retry ; gardes d'exécution inchangées.
Agent.rs est mode/OID identique à7ef ; read_file/CP, réception/ide/TaskThread/bundle et
docparsers/TTY ne sont pas modifiés par ce raccord. Le pin lecteur TTY en cours n'est
pas importé. Les choix publics et quotas restent hors périmètre.

## Passes conservées

- fcd0c0f465 /qual-v1 : Store10verts +vrai XLSX1vert +texte1vert, puis défaut de
  fixture options0/1/0 : dossier tâche non créé avant Store::open d'écriture. Cause
  et diagnostic privés conservés AVANT correction ; seules trois fixtures corrigées,
  sans assertion affaiblie, selon l'autorisation de poursuivre les montages prouvés.
- c020bcef27 /qual-v2 : **15verts puis1rouge produit**, tous0ignoré. Aucun autre test
  lancé après ce rouge. Les11purs placés après ce contrôle n'ont PAS été rejoués.

Sur c020 exact : Store **10/0/0** (2.13s), vrai XLSX **1/0/0** (1.66s), vrai texte à
extension trompeuse **1/0/0** (1.75s), adaptateur options **1/0/0**, absence d'état
**1/0/0**, racines refusées **1/0/0**. La génération XLSX réelle comporte un avis de
**758caractères/765octets**, action backend_templates(query=classeur), empreinte
correspondant au ToolDef de CETTE génération (contrôle offline des captures).
Le texte reçu n'a aucun avis XLSX.42outils/Auto dans ces deux générations, aucun
lecteur document supposé ou conseillé. Tokens modèle inconnus, aucune adoption
spontanée inférée du CallbackLlm scripté ; aucun modèle payé.

## Nouveau rouge produit : la réserve ajoutes est observée

Exact `actual_agent_refresh_does_not_advise_a_tool_revoked_by_its_own_guard` :
**0/1/0**,0.02s,rc101. Vraie boucle Agent, ToolBox de fixture révocable et octets réellement conservés
par le Store de fixture ; mailbox montée par le juge, pas un second test de réception.
Aucune politique supplémentaire dans l'adaptateur.
Après le premier appel, la garde fournit un catalogue vide et refuse réellement
backend_templates. Pourtant la deuxième génération annonce encore
`[backend_templates, read_file]` et comporte encore **1avis**. Captures avant assertion :
`trace/actual-agent-revocation.json`, catalogue courant vide, refus ok:false/not offered.

Cause recoupée : Agent::run conserve dans ajoutes les anciens opts.tools absents du
catalogue frais, puis les réétend ; il ne distingue pas ces anciens outils d'ajouts
manuels explicites. Le code est antérieur et inchangé, mais ce contrôle le matérialise.
L'indice consomme bien les options annoncées ; elles sont périmées par rapport à la
vraie garde. **Cela ne démontre pas une exécution hors droits** : l'appel est refusé.
Cela viole néanmoins cohérence catalogue/conseil/exécutable et bloque le lot.

Arrêt sans correctif Agent ni filtre de droits caché dans le hint. Une correction
future doit distinguer les ajouts explicitement enregistrés du catalogue dynamique,
préserver les premiers et retirer les capacités révoquées/changées, avec les mêmes
contrôles garde/catalogue/conseil. Ce n'est pas à contourner dans le producteur ED.
Les contrôles directs d'options None/Function/retrait et de version passent sur
l'adaptateur ; ils ne remplacent pas la révocation dans la boucle réelle, qui reste rouge.

## Reçus et reprise

Scope /qual-v2 **ROUGE101/restes[]/nettoyé**, SDK pins avant/après conformes.
[Manifeste](arrival-hint-hook-proofs-manifest.json) : **71fichiers**, SHA256
`f27e7442cbe48f06de3674056f397d9d3b19bbf8bd476f857bce54f4a9bc3690`, sous `/home/lucied/.cache/rag3weaver-build/journaux-ed` (PC uniquement). /qual-v1 reste ROUGE distinct.
Les rouges historiques f275/9beaf, compileae73/d68b, payload08b4/c886 restent conservés.
Aucun provider, Vertex, service, déploiement, nouvelle permission ou opération de file.
Ne pas déposer c020 comme vert ; reprendre uniquement après diagnostic/mandat sur
la cohérence de catalogue à révocation. Aucun redémarrage ou rejeu implicite requis.
