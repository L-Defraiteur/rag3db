# Portage P0 SystemdReadNode r4, 3 décembre 2026

## Verdict conservé

Prise du ticket [SystemdReadNode](../../tickets/closed/2026-12-02-p0-systemdreadnode-apres-le-releve.md).
À 08:30:30, r3 (`e284dafd8a`) est rendu avant tests pour conflit sur le README, master
`b5352c2e50ea7752ed1f968028500274dc45b043`. `returned.tsv` confirme et la file ne contient plus r3.
Ce retour n'invalide pas les preuves locales r3, mais ne vaut pas qualification du nouveau socle.

Archive PC : `~/.cache/rag3weaver-build/archives/t0w3r-p0-systemd-node-r3-conflict-20261203-083030/`.
Elle conserve returned/queue/log/landed, la boîte t0w3r-main et l'attestation r3, avec
SHA256SUMS vérifié. La reproduction dans le worktree neuf conserve la sortie du conflit et
le README avec marqueurs sous `reproduction/`, ainsi que la preuve JSON de préservation.
Les anciens journaux et branches sont conservés ; aucune branche distante supprimée ou forcée.
L'[historique du rouge lib r2 et de r3](01-reprise-du-rouge-systemdreadnode.md) est conservé séparément.

## Comparaison des apports

Le README de master contient les nouvelles sections Money, réponses de boîte tardives,
search_in_files et sorties longues avec handles output:. La section systemd de r3 avait été
ajoutée au même emplacement final que les deux derniers apports : conflit reproduit.
La reprise garde intégralement le README de master et insère la section systemd avant
« Exact money fields », avec un titre de niveau 2. Son contenu technique est conservé.

La suppression de cette seule section redonne exactement les octets du README de master :
SHA-256 `0756a34774edb04896d45d3cacd7af780cbc3cd7f7f1a428f33d0f762345796a`.
La comparaison des trois versions est consignée dans `r4-README-preservation.json`.

Côté registre, master a maintenant GlobNode, ChunkTextNode et SparseRankNode : la contribution
de code vaut 23, portée à 24 avec SystemdReadNode. Le minimum host/units reste explicite.
Aucun autre enregistrement ni assertion de compte n'est supprimé ou relâché.
Le nouveau témoin contrôle les trois nœuds amont, le compte exact, les ports, les paramètres
obligatoires et l'exposition brute/OpenAI. L'appel via GraphToolBox atteint le vrai nœud,
qui s'arrête explicitement à la garde absente, sans lancer SSH.

## Qualification

- Socle : b5352c2e50 ; worktree et branche neufs r4.
- `780db0c1ed` : filet d'intégration revu sur le nouveau socle avant le portage des corrections
  de compte/minimum. Les 26 cas jouent : 18 verts, huit rouges, aucun ignoré.
- `a2418fe7e3f4077673f639bee510affcb9898135` : les mêmes 26 cas verts, aucun ignoré,
  avec le compte 24 et le minimum restauré.
- La tête documentaire finale rejoue ces 26 cas et atteste les neuf jeux de features, dont
  nect4r. Les scripts écrivent leurs preuves directes ; le dépôt n'a lieu qu'après leur vert.

Ces 26 cas couvrent les sept témoins lib retournés auparavant et les 19 cas infra, dont
les deux preuves d'intégration (ports/comptes/outils et appel déclaré). Ce n'est pas une passe
lib entière d'auteur ; le pousseur garde sa qualification complète et ses e2e.
Aucune suite additionnelle imposée par tools/poste/required_suites.txt pour ces chemins.

## Reprendre

Tablette et luciepc : `~/git_workspaces/t0w3r/03-12-2026-p0-systemd-node-r4`.
Branche : `t0w3r/03-12-2026-p0-systemd-node-r4` (locale PC suffixée -pc).
Target de session : `~/.cache/rag3weaver-build/target-t0w3r`, repris par la garde de provenance.
Lib épinglée : `rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.
Tout build/test lourd passe sous poste cpu, 32G, timeout, cargo -j8.

Journaux PC sous `~/.cache/rag3weaver-build/journaux-t0w3r/` :
`r4-red-780db0c1ed.log`, `r4-green-a2418fe7e3.log`, `r4-green-final.log`, `r4-check-features.log`.
Ce dernier porte le SHA exact, l'état propre et son verdict neuf jeux.

Redépôt normal : id `t0w3r-p0-systemd-node-r4`, branche r4, témoin
`systemd_node_is_counted_with_glob_and_exposes_its_exact_ports_and_tool_schema`, suite lib,
aucune suite supplémentaire, attestation exacte obligatoire. Après dépôt, lire queue/log/returned/landed
et la boîte ; confirmer PR fusionnée et commit ancêtre de master avant de fermer le ticket.

P0 est indépendant du coffre M1/M2. Aucun service réel, clé ou déploiement n'est touché.

## Livré et ticket clôturé le 3 décembre 2026

P0 livré par PR1231 (commit 0470610d6b, train da818e1fda), suivi par PR1233
(88bfee518a), tous ancêtres vérifiés de master. La seconde passe du pousseur est VERT,
dont 117 témoins navigateur verts. Le [ticket P0](../../tickets/closed/2026-12-02-p0-systemdreadnode-apres-le-releve.md)
est clos avec les preuves ; le ticket navigateur reste distinct et ouvert.
Aucun nouveau test, service, clé, déploiement ou chantier engagé pour cette clôture.
