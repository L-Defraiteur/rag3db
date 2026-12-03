# Raccord B2 au parcours IDE gardé

## État

Qualification en cours, doubles locaux exclusivement. Le témoin quotidien indépendant reste acquis dans [le rapport01](01-cumul-quotidien-sur-registre-de-demo.md) ; il ne prouve pas à lui seul la filiation du parcours IDE. Aucun Vertex.

Source runtime reçue d’Archi :130444de4b8b41e92fd75fafa2b6c0fffec62368, rapport publié sur d33aab1f3e : `docs/rag3weaver-archi/03-12-2026/01-b2-raccord-admission.md`. Ses57 tests ne sont pas assimilés au parcours IDE. FD554dfab1a0 est ancêtre de notre branche ; FD et daily75c2 retrouvés dans landed.tsv à luciepc. Aucun fichier runtime d’Archi modifié ici.

## Rouge diagnostiqué avant rejeu

Le montage historique repris sur333c883c4b ne déclare pas teammate.delegation et ne facture pas ses doubles. Sur le nouveau runtime, l’AgentTurn borné refuse : `bounded delegation has no controller scope; graph session/limits cannot create a root`. Aucun appel HTTP analyste ; le parent affiche un échec et aucun fichier résultat n’est écrit.

Première portée validation-m6nbojz6 :1FAIL/0ignored,21.41s, arrêt du harnais sur attente du journal avant export trace. Film conservé. Source diagnostic8ec693666c : export des traces avant assertion de journal, sans rendre le refus vert. La trace contient le refus exact, le retour au parent, l’UI et les journaux. Les erreurs de fermeture FTS après panique figurent aussi au premier journal ; elles ne sont pas effacées ni présentées comme qualification de durabilité.

Dossiers PC sous `~/.cache/rag3weaver-build/` :

- banc-b2-ide-red-20261203-333c883c4b ;
- banc-b2-ide-diag-20261203-8ec693666c.

## Montage à vérifier

Source2f6e6f96ac : politique du contrôleur dans le backend temporaire commité avant création de tâche, max_depth1/max_usd0.1/timeout_s120. Limites enfant inchangées : profondeur1/0.05USD/30s. Aucun Scope fabriqué par le harnais ; aucune identité facturée injectée. Le runtime doit émettre les identités et transmettre son autorité.

Un seul MeteredLlm enveloppe chaque client brut (parent, analyste et auxiliaire), puis les gardes d’identité/capture restent devant la génération. Le ledger de l’hôte et ceux des clients désignent le même registre persistant de preuve. Prix synthétique dédié1USD/million de tokens sortie, entrée0, daily10/monthly100, aucune exemption privée. Le registre quotidien indépendant conserve son prix0.5USD/token. Aucun préchauffage de l’historique pour réduire une réserve B2.

L’oracle reste A17 seul, source CSV, fichier reports/dispatch.md et résultat/délégation visibles. Les assertions supplémentaires demandent une paire réserve/règlement par génération, identités non humaines, même racine entre pas, session de la vraie tâche, enfant analyste et ancestor_runs exact vers le parent. Les identités et lignes observées doivent décider du résultat, sans déduire leur validité du seul succès A17.

## Reprendre

WT privé tablette/PC `~/git_workspaces/banc/02-12-2026-equipe-ide-deux-agents`, branche `banc/03-12-2026-b2-parcours-garde`, base130444de4b ; anciennes branches préservées, nouvelle tête poussée2f6e6f96ac. Target unique de session conservé. Passe suivante : banc-b2-ide-metered-20261203-2f6e6f96ac, posteCPU/32G, portée commune, Cargo-j4, lib épinglée2589c50f, sans GPU/service/7991.

Restent à constater : résultat de ce passage, filiation/coût effectifs et refus de borne dans le parcours gardé. Annulation physique silencieuse, reprise durable et campagne réelle demeurent non qualifiées. Le ticket équipe reste ouvert.
