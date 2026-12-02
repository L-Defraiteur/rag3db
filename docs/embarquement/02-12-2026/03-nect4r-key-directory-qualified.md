# nect4r lot 3 : contrat Directory et NewKey qualifié pour 3d

2 décembre 2026, reprise explicite de Lucie après console#36 et pin/paliers#37.
**Contrat livré**, pas déclaration que tout le lot3 est achevé.

## Tête à reprendre

Dépôt privé L-Defraiteur/nect4r, PR38 fusionnée :
**aa12fbb264f7abbc851b8b8d1d75f83df5d01574**.
Tête de branche **6e58992df7029a5ac5387322a3100733a6d3a04a**, ancêtre vérifié
d'origin/main après fetch, worktree propre et branche distante conservée.
CI46980550350, deux jobs test+console SUCCESS avant fusion ; console inclut
frontend et Rust avec feature console. Aucun pin ni fichier Cargo modifié :
rag3weaver364a49362e3ab019ad8336fbcdb1045600192d48, Money disponible.

Worktree luciepc :
`~/git_workspaces/embarquement/02-12-2026-key-directory-contract`, branche
`emb/2026-12-02-key-directory-contract`. Target existant
`~/.cache/rag3weaver-build/target-embarquement-nect4r` sous posteCPU16G/swap0.
Aucun déploiement, service en place, clé réelle ni fournisseur réel touché.

## Contrat et raccords

Dans nect4r : `src/directory.rs`, documentation exacte
`docs/2026-12-02-key-directory-contract.md`, ticket fermé
`docs/tickets/closed/2026-12-02-complete-key-directory-contract.md`.

- NewKey/KeyRecord : expiration finale, modèles permis ([]=aucun), CIDR
  ([]=partout), trace=false par défaut, limites déclarées. KeyLimits utilise
  Money mensuel non négatif à scale exactement6 et tokens_per_minute optionnel.
  Le JSON public reste monthly_cap_micro entier avec sa devise, pas un
  changement de forme Money implicite ni un arrondi.
- KeyPatch/update_key : garder/effacer/remplacer distincts pour expiration et
  limites, validation avant mutation ; KeyFilter.service_id disponible.
- Rotation sous une seule écriture : nouveau key_id, politique et expiration
  finale héritées, borne rotation_expires_at séparée et minimum avec la fin
  finale. Débordement refusé ; un prédécesseur ne publie qu'un successeur.
- Directory::tenant_currency et MemoryDirectory::set_tenant_currency explicitent
  la devise avant émission. KeyRecord.currency=None porte l'absence réelle.
  Aucune devise EUR/USD/fournisseur inventée ; mismatch et mauvaise échelle refusés.
- GET /v1/models filtre les deux formats ; les deux routes d'inférence refusent
  un modèle interdit avant connect. Les CIDR sont appliqués au pair socket
  réel (RequestContext.peer), pas X-Forwarded-For ; cookies de console et
  consentement/événements relisent aussi la politique réseau.
- Les compteurs de réservation ne sont pas livrés. Une clé portant des limites
  reçoit503 key_limits_unavailable avant fournisseur ; stocker un plafond
  n'autorise pas une exécution sans plafond. La trace est un choix conservé,
  pas une chaîne de capture prétendument livrée.

## Rouge puis vert et preuves

- Source0fdd4379b31e166b1cb97cc105ceeede55490019 publiée :10témoins
  MemoryDirectory compilent puis échouent aux assertions attendues, rc101,
  aucun ignoré. Source23e6d04026f5d3a3972462c0882ffd0f966453c8 :10verts.
- Source84c2c360f0176bdef2942a97ba6b6354555bae41 publiée :6témoins HTTP
  réels sur clés synthétiques et faux fournisseur loopback,5rouges/1contrôle
  positif vert. Le compteur du faux fournisseur prouve l'appel qui aurait
  dû être refusé avant raccord ; ce ne sont pas des échecs de compilation.
- Source comportementale7bceb4104a0ce71cd8099cadf6e198057c950031 : suite
  entière cargo test --locked --no-fail-fast, **107PASS/0FAIL/0ignoré**,
  dont10contrat et6HTTP verts. La tête finale6e58992 contient ensuite docs,
  commentaires et clarification OpenAPI, puis passe les deux jobs CI.

Bruts : emb-key-contract-20261202-red/green/full et emb-key-http-20261202-red
sous ~/.cache/rag3weaver-build à luciepc ; les16fichiers sélectionnés sont
manifestés dans nect4r/docs/key-directory-proof-manifest.json. Copie tablette
`~/.cache/embarquement-notes/key-directory-20261202/`,16tailles/SHA revérifiés,
23106octets. JSON de CI avant merge et reçu de fusion conservés séparément
dans le dossier full sur PC. Aucun secret de fournisseur ni clé réelle dans ces preuves.

## Dépendances réelles restantes

Arbre a reçu aa12fbb comme base qualifiée pour écrire 3d : création, lecture,
PATCH, rotation, révocation, fermeture des sessions, pagination, conversion
RFC3339 et refus inter-tenant. Il peut les tester avec le contexte explicite
du MemoryDirectory. Pour un raccord complet en service :

1. Le backend Tenant/Account/Service du lot3 doit charger la devise et vérifier
   l'existence/appartenance du compte ou service. Une chaîne account dans NewKey
   n'est pas cette preuve ; aucune route ne prend le tenant depuis son corps.
2. Key.currency est requis par le draft d'API ; si le contexte n'est pas chargé,
   refuser la réponse ou expliciter son indisponibilité, pas choisir une devise.
3. Current spend/tokens/reserved nécessite les compteurs du lot5 ; aucun zéro
   fictif à fournir. Sa représentation indisponible doit être explicite dans
   le contrat HTTP avant exposition, ou attendre les vrais compteurs.

Suivi ouvert :
`docs/embarquement/tickets/2026-12-02-le-directory-de-nect4r-ne-charge-pas-encore-le-contexte-tenant-persistant.md`.
Les mesures mémoire et la primitive PK chez hotfixs restent séparées : elles ne
bloquent pas ce contrat sans feature native et ne qualifient pas un backend persistant.

## Reprendre

Le contrat est sur main ; ne pas rejouer le rouge ni ouvrir de clé réelle.
Lire d'abord la tête privée actuelle et le rapport ci-dessus. Pour le stockage,
reprendre le ticket ouvert avec ses invariants de restauration/isolement et
les primitives déclaratives de rag3weaver. Pour3d, coordonner les handlers chez
Arbre sur aa12fbb ou son descendant, sans modifier son worktree ni réécrire
ses fixtures. Aucun travail persistant à arrêter côté Embar à la fin de ce lot.

Suite dans la nuit du2au3décembre : backend préparé et qualifié en privé,
[rapport et Reprendre](../03-12-2026/01-nect4r-directory-persistant-prepare.md).
PR41 reste brouillon pour la CI native/SDK réservé à Lucie ; le lot3 complet n'est pas déclaré terminé.
