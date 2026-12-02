# Services : contrat qualifié et raccord console

## Reprise

Lucie attribue les handlers HTTP Services à Arbre, qui transmet le contrat
qualifié à nect4r-main. Pin vérifié : nect4r PR43 fusionnée
8040ce5c1f6e41c96becfe3a48698c0a5783ce97, deux jobs CI verts sur29cc798,
présence sur origin/main. Nouveau worktree de console depuis ce pin :
`~/git_workspaces/nect4r-main/03-12-2026-services` sur luciepc, branche
`nect4r-main/03-12-2026-services`.

Relus : maquette Access v8, OpenAPI Service/ServiceWrite, ports
service_context.rs, rapport HTTP et même ticket parent du dépôt nect4r.
Pas de deuxième ticket, ni changement des handlers ou de la persistance.

## Livré dans le raccord

Liste paginée, lecture du service choisi, création, modification nom/budget/limites,
accès aux clés borné à l'ID du service lu. Les actions Keys sont réutilisées ;
type et ID restent fixés à Service lors d'une création dans ce périmètre.

Devise uniquement depuis le budget non nul du service lu. Sans ce contexte,
ajout de budget indisponible et dépense monétaire non formatée ; aucune devise
prise à un autre service ou à des clés. Tokens/min omis reste indisponible.
PATCH distingue absence, null et zéro ; suppression de tout limits et d'un seul
plafond sont distinctes. Les int64 hors de la plage JS ne sont pas réémis arrondis.
Les cinq refus503 restent explicites, sans succès ni rollback inventé. Pas
d'admission réelle, OAuth, rôles ou rotation planifiée déduits des observations.

Source1b6af5a :139 frontend sans ignoré, build/check-dist et les deux scénarios
Chromium(Keys/Services) verts sous poste cpu8G.16 témoins publiés puis rouges
avant implémentation ; deux légendes d'unité incorrectes repérées à la revue
visuelle, reproduites rouges puis corrigées. Les montants affichés en monnaie
et les champs saisis en micro-unités ont des légendes distinctes.

Rapport autonome dans nect4r : `docs/2026-12-03-console-services.md` ; manifeste
`docs/console-services-proof-manifest.json`. Bruts luciepc sous
`~/.cache/rag3weaver-build/nect4r-main-services/`. Tout est synthétique : vrai dist
construit, stand-in HTTP et Chromium sur127.0.0.1. Ces preuves UI ne qualifient
pas un backend persistant ou un fournisseur réel. Aucun déploiement, service
de Lucie, clé réelle ou secret utilisé. PR44 fusionnée en c8449cde0fc31cb4319ea47a36443271caea3b35 après les deux
jobs verts du run46997615604 sur1be58e4b94fb7e7246126a70384372f1bac0a01d.
Le commit est ancêtre de origin/main ; arbrebb0a4f08d554e93c39b18157025d453265be4b9a
identique au merge testé. Clôture documentaire du même parent dans nect4r,
sans changer les frontières de persistance et d'usage ci-dessus.

## Ruche, indépendante

Lecture queue/log/landed sur luciepc pendant cette reprise : les deux lots
`ide-i18n-base`(b527f1e894) et `hive-usage-page-clean`(d85fd1219e) sont pris
ensemble par le pousseur depuis00:37, train reposé de7b52f2aa. Aucun atterrissage
confirmé à ce relevé. Ne rien rejouer ni modifier dans leurs worktrees.
Usage.tsx attend toujours les deux fusions réelles, puis un worktree neuf.
Les décisions de domaine et recharge réservées à Lucie restent en attente.
