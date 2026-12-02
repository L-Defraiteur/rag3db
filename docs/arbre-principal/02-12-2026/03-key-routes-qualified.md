# Raccord des routes de clés — 3d, 2 décembre 2026

Reprise explicitement autorisée par Lucie après #38, base nect4r
aa12fbb264f7abbc851b8b8d1d75f83df5d01574. Le contrat Directory suffit aux routes
avec injections et données de test explicites ; le backend persistant et les
compteurs réels restent chez Embar et lot5.

## Livré et limites

PR privée [nect4r39](https://github.com/L-Defraiteur/nect4r/pull/39), tête
f29fc5df60bcbf8866900dedfa75202ac47135fe, fusionnée en
**0f1747efab3688312d71c115c64007085aad67ee** après CI46986830712 :
les deux jobs test et console sont SUCCESS. Liste/création/lecture/PATCH/révocation/
rotation, Admin ou session, origine contrôlée pour les écritures cookie,
isolation tenant, filtres et pagination, dates exactes et Money6. Révocation
ferme les sessions de la clé. Un bearer Service ne retombe pas sur un cookie
Admin. Le secret n'est montré qu'à émission et rotation.

Ports KeyAssociations (propriété Account/Service) et KeyUsage (Current et
projections explicites avant création/rotation), indisponibles par défaut.
Devise absente, propriété non résolue ou compteurs indisponibles refusent avant
mutation. Cela vaut aussi pour la révocation : un 503 ne signifie pas révoqué.
Aucun zéro inventé, aucune devise déduite. Directory partagé inchangé.
Le backend persistant, les compteurs vivants et l'admission des plafonds ne sont
pas qualifiés par ce lot. Les clés plafonnées conservent leur refus existant
avant provider en attendant lot5. Curseur lié au tenant/filtre, pas snapshot.

## Témoins et preuves

fdeb57a : huit vrais HTTP compilés puis rouges404 (0/8, rc101) avant handlers.
63a63ada1dde61733f2d52483fc295f107a72650 : huit HTTP verts, suite Rust115 succès
sans feature /116 avec console, aucun échec ni ignoré. Frontend102 succès,
build/check-dist verts. 0d20f2c renforce le même juge de liste : authentification
d'un autre tenant pour rejouer le curseur, PATCH étranger refusé sans mutation ;
huit HTTP verts. Un formatage global parasite non commité a été retiré du WT ;
la CI de la tête publiée atteste la source finale exacte.

Logs PC ~/.cache/rag3weaver-build/arbre-key-routes-02dec, manifeste publié
nect4r docs/key-routes-proof-manifest.json, SHA
48cab606f7d0cb4113d22dec0b02e828d9347e9e9456abf532d20e8861245272.
Copie locale arbre-key-routes-02dec-local-r1 dans la même racine cache : les
16 fichiers ont été réempreintés taille/SHA, zéro écart. Refus de lancement
pré-publication sans test invoqué conservé distinct des rouges causaux.

Aucun service de Lucie, provider réel, clé réelle ni DB persistante. Serveurs
locaux des fixtures arrêtés après témoins. Poste cpu/timeout/jobs8, target dédié
session target-arbre/02-12-2026-nect4r-lot0, 26490783950 octets au relevé.
Ressources et branches des autres lots préservées.

## Reprendre

WT luciepc ~/git_workspaces/arbre/02-12-2026-key-routes, branche
arbre/2026-12-02-key-routes. Ticket nect4r corrigé sous docs/tickets/closed/,
rapport détaillé docs/2026-12-02-key-routes.md. CI privée verte avant fusion, HEAD ancêtre de main après fetch,
propreté et absence de rebase vérifiées. Arbre fusionné identique à la tête CI.

L’API GitHub a refusé l’adresse Gmail explicite (Invalid email address), sans
mutation de la PR. Fusion Git sur branche distincte, auteur et committer Gmail
contrôlés, après dernier fetch inchangé et vérification des deux jobs verts ;
push normal sans force, PR reconnue MERGED. Incident de compte non résolu :
[ticket](../tickets/2026-12-02-github-refuse-ladresse-personnelle-explicite-a-la-fusion.md).
Aucun scope élargi ni compte de Lucie modifié. Les logs CI et le refus sont
conservés en plus dans la racine PC des preuves.

La dépendance backend explicite reste distincte : Embar implémente
KeyAssociations et hydratation persistante, lot5 fournit observations/admission.
Ne pas remplacer ces indisponibilités par un succès factice. Aucun déploiement
ni opération réservée à Lucie déduit du raccord.

Le lot0b précédent a bien atterri dans rag3db via PR1178, fusion
ed1b976bf5de998c281855e9638f54bbc6f12101, selon log/landed relus sur luciepc.
Aucun redépôt de ce lot.


## Correction du dépôt documentaire

Le dépôt arbre-key-routes-qualified-02dec a été rendu rouge le 2 décembre à
23:44:14 : en-tête du ticket d’identité écrit en prose, non reconnu par la garde
(État/Famille/Gravité manquants). Le ticket reçoit tous les champs du format
canonique de docs/tickets/README.md, pas seulement les trois diagnostics.
Qualification de check_tickets sur arbre Git exporté avant redépôt ; aucun
rejeu de nect4r ni changement de la PR39 déjà fusionnée.
