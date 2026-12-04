# Embarquement — passation du 4 décembre pour Claude le 5 au matin

Pause demandée par Lucie : aucun nouveau travail produit, build, essai, appel
payant ou rejeu. Toutes les opérations et preuves restent sur luciepc. Aucun
dépôt en file, fusion, modification du principal ou suppression pour cette passation.

## Depuis la dernière consignation

La reprise du 3 décembre a uniquement vérifié et consigné les dépendances dans
`/home/lucied/.cache/embarquement-notes/reprise-pc-20261203/etat-reprise.json`.
Aucun nouveau code produit ni test depuis cette reprise. Le 4 décembre : vérification
RO des branches et PR, worktrees propres, rédaction de cette passation seulement.

Le correctif d'arrêt de fixture est livré : PR1236, source
`23bc7477cc1f48b851920e754bd7ceb70d8b97ab`, landed
`b60d1dc733f93435445adea22fe5c00547857e38` le 3 décembre à11:35:45.
Seul son ticket est clos par PR1237/`10ef90e2bb174169b2d7447e7fd25f4c06f2eb1b` :
`docs/tickets/closed/2026-12-03-un-arret-de-fixture-peut-etre-absorbe-pendant-le-demarrage-d-un-thread-http.md`.
CP a ensuite signalé son lot intégré par PR1238/d81e1f10aa ; cela ne qualifie pas
le backend lexical d'embarquement rendu séparément.

## Tests réellement exécutés et limites

Lors du correctif, avant cette pause : juge de sortie rouge puis trois cas Python
verts (ordinaire, restauration du verrou, chargement avant écoute), événement final
unique et aucun survivant. Rust exact arrêt1/0/0 en0,43s et profil étranger1/0/0
en0,13s. Sélection activation38 réussis/1 ignoré (fournisseur réel distant NON
qualifié), attestation finale9/9 sur23bc7477cc. Rouge initial de compilation
Command conservé, puis corrigé. Les deux exacts sont sans ignoré.

Ces verts ne localisent pas le wait4 ni l'origine du signal de la passe66069.
Aucune attribution historique au lot CP, aucune réouverture du ticket fermé du13nov.
Aucun test, build ou appel fournisseur exécuté pour cette passation.

## WIP, tickets et dépendances

- Directory persistant : PR41 OPEN/DRAFT revérifiée, tête
  `57e52fc835d455eb45f179cf2f6f2938f0f1077e`, code qualifié0e27dd573e :
  124natifs/117sans feature,0ignoré (qualification antérieure, pas rejouée).
  Ticket `docs/embarquement/tickets/2026-12-02-le-directory-de-nect4r-ne-charge-pas-encore-le-contexte-tenant-persistant.md`.
- Adaptateur Services : PR46 OPEN/DRAFT revérifiée, tête
  `3e1845f00e75e92df12340ce0e9421ea837b04fb`, codeaa29924 :
  137natifs/122sans feature,0ignoré (antérieur, pas rejoué).
  Ticket `docs/embarquement/tickets/2026-12-03-le-backend-persistant-doit-respecter-le-port-services.md`.
- Dépendance lexicale `emb-lexical-backend-02-12` : dernier verdict officiel lu
  3décembre07:20:35, ROUGE navigateur sur6c4090abde, second rouge sans rejeu.
  Absent de queue.tsv et landed.tsv au contrôle. Ne pas redéposer une tête identique.
  Refus ancre, préconditions arbre/chat et focus ont des suivis distincts ; ne pas
  inventer une cause commune ni confondre avec l'arrêt de fixture désormais corrigé.
- Choix du couple final41/46, publication/accès/activation SDK et vraie CI native
  restent réservés à Lucie. Une CI ordinaire sans native-store ne suffit pas.
  KeyUsage/ServiceUsage, compteurs et réservations restent lot5 ; aucun zéro inventé.

## Reprendre sur luciepc exclusivement

Worktree de cette passation :
`/home/lucied/git_workspaces/embarquement/2026-12-03-reprise-pc`.
Branche personnelle `cx-emb-reprise-pc-20261203`, parent avant ce rapport
`9783e30b58bcab845598750e38f7150f39723036` ; SHA du rapport : tête de cette branche,
vérifiée contre le distant après push. Ne pas fusionner ce vieux parent par automatisme.

Worktrees privés nect4r propres, branches/têtes publiées :

| Chemin PC | Branche | HEAD |
|---|---|---|
| `/home/lucied/git_workspaces/embarquement/02-12-2026-tenant-directory-store` | `emb/2026-12-02-tenant-directory-store` | `57e52fc835d455eb45f179cf2f6f2938f0f1077e` |
| `/home/lucied/git_workspaces/embarquement/03-12-2026-service-directory-adapter` | `emb/2026-12-03-service-directory-adapter` | `3e1845f00e75e92df12340ce0e9421ea837b04fb` |

Sources rag3db sauvegardées : `cx-emb-fixture-stop-fix-20261203-r1` à23bc7477cc,
`cx-emb-fixture-stop-delivery-20261203-r1` àcf11d6e6ea, SHA distants recoupés.
Target prévu `/home/lucied/.cache/rag3weaver-build/target-emb-reprise-pc`, non créé.
Ancien target-emb-fixture-stop absent au contrôle ; ne pas le recréer pour refaire un vert.
Films futurs : `/home/lucied/.cache/embarquement-notes/reprise-pc-20261203/films`,
aucun nouveau film produit. Aucun nouveau transfert vers la tablette.

## Preuves privées à conserver, non publiées

Sous `/home/lucied/.cache/rag3weaver-build/` :

- `archives/emb-activation-ro-20261203-101944` : relevé vivant initial.
- `archives/emb-activation-final-20261203-103530` : verdict lib124 et reproducer.
- `emb-fixture-stop-fix-20261203-proofs` :48 fichiers, manifeste SHA256
  `221f572446f9d9c0b5080533d22eb0d75ec6c968c3bd1ca6409c1f4400629568` ;
  rouges, exacts, nettoyages et attestation. Présence PC revérifiée, pas de nouvel archivage.
- `emb-tenant-directory-20261202-proof-manifest.json` :77 preuves Directory ;
  `emb-service-adapter-20261203-proof-manifest.json` :16 preuves Services.
  Rapports détaillés dans `docs/embarquement/03-12-2026/01-nect4r-directory-persistant-prepare.md`
  et `02-adaptateur-services-persistant.md`.

Notes privées : `/home/lucied/.cache/embarquement-notes/reprise-pc-20261203/`,
et reçu de clôture sauvegardé sur PC dans
`/home/lucied/.cache/embarquement-notes/emb-fixture-stop-delivery-20261203/receipt.json`.
Ces preuves/notes restent privées ; aucun secret, base, vidéo ou target ajouté au Git.
Aucun changement produit non commité connu dans les trois worktrees contrôlés.
Aucune preuve unique connue restante seulement sur tablette ; ne pas supprimer ses fichiers.

## Verrous et première action utile

Aucune commande produit de cette session active. Poste :0/4 lourds, aucune mesure
ni réservation GPU au contrôle ; cela ne garantit pas la disponibilité demain.
Aucun verrou pris pour cette passation, aucun service réel touché.

Le 5 au matin, relire les tickets et la file/log/landed sur PC, vérifier les
nouveaux pins correcteurs des refus navigateur avec leurs propriétaires, puis
vérifier si Lucie a levé les dépendances SDK/CI native et choisi le couple41/46.
Sans ces éléments, consigner le blocage, garder les PR brouillon et les tickets
ouverts, sans passe identique. Pour un travail autorisé disponible, créer un
worktree PC frais sur la base compatible du moment, target propre à la session,
sous poste et budget déclarés. Aucune reprise avant le feu vert de Lucie.
