# Indice local : format vérifié et catalogue final

Même [ticket de découverte](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md),
PC uniquement. Source qualifiée **3bf6acd98849459e7620cc8ea1222b5a14172a0a**, branche
`codex/ed-format-hint-local-04dec`. Pas de dépôt en file ni de raccord au scénario Banc.

## Contrats épinglés AVANT diff

Ticket complété et publié53cc195d7d avant code. Archi
**be2488a7b7d3b0981bca861f893878af557ef023** : référence privée scope/handle/path/bytes/sha256,
chemin `pieces/id/file-nom` du workspace, vérification scope puis version lors de la
résolution. Ce composant reste distinct de la réception HTTP. La PJ est le fichier
du workspace ; pas de stockage caché à recopier, ni backend/parser requis.
TTY **a25fa59add0830a1ac9fe7c1435910844e2549da**, blob format_probe
**ac06a3d070ae6a2e05fa0f50ffa9b55126fafbbf** relu sur7faafad482 : flux Read+Seek autorisé,
aucun chemin ; XlsxContainer métadonnées seulement ou Unknown(reason), bornes proposées
256KiB lus/128read-seek/256entrées/64KiB XML. Aucune validité des feuilles inférée.
ED ne copie, n'importe et n'appelle ni le stockage privé ni la détection TTY.

## Ce qui est implémenté

`format_hints::for_occurrence` est une fonction pure sans accès fichier ni outil :
référence déjà résolue par son propriétaire, scope courant, version observée, fait de
format, déclencheur et catalogue final. Les objets sont empruntés, pas désérialisables
comme une nouvelle API publique. Leur provenance/autorisation reste à l'appelant.
Le producteur vérifie la cohérence scope/forme/version, pas les octets ni le disque.

Une liaison DirectRead est facultative et fournie séparément par le propriétaire
qui a établi la lisibilité de cette occurrence/version par ce lecteur. Son appel
est conservé, pas déduit d'un enum backend : nom, arguments et empreinte du contrat
offert doivent toujours coïncider. Le lecteur document existant est `describe_document`.
Version SHA exigée dans l'appel, chemin relatif ; schéma valide et action<=2048octets.
Catalogue retiré, schéma changé ou doublon de nom invalident l'ancienne action.
Une référence de workspace n'autorise pas par elle-même la source fichiers d'un
backend créé : **aucune liaison de ce type n'est inventée**.

À défaut, seule la découverte `backend_templates` effectivement offerte et acceptant
les arguments peut être proposée : query="classeur", mot présent dans le README livré
donnees. Pas de classement selon le prompt, ni moteur de recommandation ou nom métier.
Le texte distingue découverte de capacité et lecteur déjà appelable ; aucun import
ou backend requis pour recevoir/conserver le fichier. Sans action autorisée valide,
ou avec inconnu/texte/CSV, aucun indice XLSX. Les gardes réelles de l'outil s'appliquent
encore lors d'un futur appel : l'indice n'est jamais une capacité d'exécution.

Deux formulations : arrivée ou lecture texte inadaptée ; métadonnées de conteneur
reconnues, cellules non validées, aucun appel automatique. Un seul appel proposé,
texte<=512caractères, empreinte du contrat plutôt que schéma complet injecté.
**Aucun point d'appel en production ajouté** : réception, read_file, raw, contexte
modèle et intégration future restent les propriétés séparées convenues.

## Rouge conservé et vert exact

Rouge historique **5af16616b40c449d8f72dfc86421d8b08805b0c6**,0/1/0 rc101 : producteur de
contrat local None, pas un défaut d'ingress observé. Preuves/diagnostic8f3c946118 et
clarification workspace8654a35552 restent des têtes séparées conservées.
Les six mêmes fonctions de témoin appellent maintenant le producteur pur, à travers
un adaptateur fixture explicite portant référence et liaison de lecture autorisée.
Aucun chemin, contenu ZIP ou format prétendument reçu n'est présenté comme une preuve.

Sur **3bf6acd98849459e7620cc8ea1222b5a14172a0a** :

- **11/0/0** frontière locale : arrivée/lecture distinctes, direct/découverte/absence,
  filtre enfant réel selected_tools et liste vide, recomposition/révocation,
  scope/version/référence, absence de liaison, schéma modifié/doublon/backend requis,
  texte/CSV/inconnu sans mutation et requête sourcée dans le contenu livré.
- **12/0/0** politiques outils existantes ; **3/0/0** découverte existante.
  Total **26/0/0**, sans test ignoré. Pas de nouveau rouge pendant cette passe.
- `cargo check --lib --no-default-features` vert : producteur indépendant du natif.
- Scope final **VERT/code0/restes[]/nettoyé**, tickets960verts/diff propre/arbre propre.
  Target session **6 943 494 144octets**. SDK2589 quatre pins avant/après conformes,
  aucune mutation de la bibliothèque. Aucune attestation maps/GPU revendiquée.
- Audit12chemins protégés mode/OID exacts à la base5af : réception, teammate, UI,
  lecture CP, adaptateurs, façade/routage, docparsers. Absence du stockage privé dans
  cette branche conservée ; aucune importation implicite du candidat Archi.

Mesures sorties par le vrai producteur testé : **230–294caractères**, **236–302octets**
de texte ; arguments proposés20octets (découverte) ou142octets (lecture fixture).
Ce ne sont ni les tokens d'un modèle, ni son contexte total : **tokens inconnus**.
Aucune génération modèle ni adoption spontanée, aucun décompte de détours réels.
Le texte est visible au niveau du retour de fonction ; pas encore dans un contexte
modèle ou un navigateur. Aucun test de réception, détection, bytes ou lecture réelle
de classeur attribué à ces11juges. Le contrôle brut constate absence de branche/raw
et de mutation ; il ne remplace pas la qualification du vrai read_file de CP.

## Reprise et reçus

PC source : `/home/lucied/git_workspaces/ed/04-12-2026-format-hint-local`.
Journaux : `/home/lucied/.cache/rag3weaver-build/journaux-ed/format-hint-local-20261204-green-v1` ; rouge historique sous
`format-hint-boundary-20261204-red-v1`. [Manifeste](format-hint-local-manifest.json) :
**36fichiers**, SHA256`584bc25cf5446e807cab62c3db2ba4d227256e42fac3236168d6e7b6685af627`.
Aucune copie vers tablette, aucun service, fournisseur, Vertex, déploiement, droit
nouveau ou opération de file. Réception Archi, sonde TTY et retour contextualisé CP
restent à composer explicitement ; ce pin ne les livre pas par héritage.
