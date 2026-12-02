# Reprise t0w3r-2 : les comptes de produits (S3)

Le départ de Lucie remplace la pause générale. S2 est fusionné par PR 1174 (`f4f3ba741a`), les logos par PR 1172
(`54f13cf800`) : queue/log/landed relus à luciepc et fusions confirmées dans l'ascendance de master.

## Le lot

Ticket `docs/luciformresearch-site/tickets/2026-12-02-s3-la-connexion-google-et-les-comptes.md`.
La branche `t0w3r-2/02-12-2026-accounts` part de `93c2de439c`. Les deux worktrees, tablette et luciepc, sont
`~/git_workspaces/t0w3r/02-12-2026-accounts`. Le target unique à luciepc est
`~/.cache/rag3weaver-build/target-t0w3r-2` ; les journaux sont dans `~/.cache/rag3weaver-build/t0w3r-2/`.
L'arbre principal et les lots en cours sont préservés.

La table publique peut désigner `auth.json`. La brique commune fournit OIDC en code d'autorisation + PKCE,
validation des jetons RS256/ES256 avec JWK, cookie transitoire HMAC à état consommable une fois, sessions opaques
dont seul le SHA-256 persiste, révocation courante/globale/nommée, origines exactes et durées par produit.
Le backend `accounts` déclare les quatre entités convenues ; son adaptateur transactionnel réutilise le schéma,
les identités du catalogue et les types des paramètres. `signals: []` admet désormais les entités sans contenu
cherchable ; aucune duplication de schéma ni faux champ de contenu pour stocker des empreintes.

Guide autonome : `extension/rag3weaver/docs/product-accounts.md`. README mis à jour.

## Preuves

- `610406ee32` : jeton signé valide refusé, témoin cryptographique rouge.
- `b27ee5e70e` : routes pures 404 au lieu du flux demandé, rouge avant branchement.
- `866a9cd120` : vrai hôte, `/auth/google/start` 404 au lieu de 302.
- Stockage : refus d'une entité sans contenu malgré `signals: []`, puis défaut de typage d'un NULL ; causes
  diagnostiquées avant rejeu. Les paramètres prennent leur type déclaré, y compris les NULL.
- `afda41a83b` : 14/14 comptes (`s3-accounts-complete.log`) et 11/11 entrée publique (`s3-host-complete.log`),
  sans sauté. Le vrai hôte connecte/déconnecte un navigateur et garde `/etat` refusé sans jeton local.
  Le stockage survit à la réouverture et défait un compte/identité si l'écriture de session échoue.

Les tests appellent un faux fournisseur local, avec des clés synthétiques (la fixture RSA existante du projet
comprise). Aucune requête Google, aucun secret réel créé, lu ou migré. L'adaptateur d'injection locale ne sera
utilisé avec des valeurs réelles que par Lucie ; le raccordement au coffre a son ticket.

Le dépôt initial `site-accounts-s3` (`d942f5c657`) a été retiré avant sa prise : la relecture a révélé que le
callback validait les temps du jeton à l'arrivée de la requête, avant l'échange réseau. Le témoin retardé,
`oidc_claim_times_are_checked_when_the_response_arrives_not_before_the_exchange`, est rouge sur `bef0e35c45`
(401 au lieu de 302 pour un jeton émis pendant l'échange). L'horloge ancrée en UTC inclut désormais le temps
monotone écoulé ; validation après réception, dates de session et accès au dépôt après acquisition du verrou.
Le même témoin refuse un jeton expiré pendant l'échange. Aucun relâchement des contrôles `iat` et `exp`.

## Suites et limites

- `docs/luciformresearch-site/tickets/2026-12-02-remplacer-l-injection-locale-auth-par-handlesource.md` :
  raccordement au coffre après M2, avec mémoire/t0w3r-main.
- `docs/luciformresearch-site/tickets/2026-12-02-la-place-publique-est-relachee-avant-le-fil.md` : course héritée
  de S2 dans la borne des fils publics ; à corriger avant mise en ligne.
- S4 reste séquentiel : il réutilisera l'entrée publique après stabilisation et atterrissage de S3, depuis
  le master courant. Son API front `lib/api.ts` est relue ; aucun fichier du dépôt du site n'a été modifié.
- S5/S6, secrets, hébergement, textes et mise en ligne attendent toujours les décisions prévues de Lucie.

## Reprendre

La branche distante est la source de la tête courante : `git ls-remote origin refs/heads/t0w3r-2/02-12-2026-accounts`.
Relire queue/log/landed et la boîte `t0w3r-2` avant tout dépôt ou rejeu. Ne pas redéposer un lot pris ou fusionné.
L'attestation finale doit nommer cette tête exacte et un arbre propre ; les journaux décisifs sont
`s3-check-features-final.log`, `s3-accounts-final.log`, `s3-host-final.log` et `s3-e2e-code-sync-final.log`
à luciepc dans le dossier de journaux ci-dessus. Une absence ou un rouge n'est pas une passe acquise.

La première attestation a refusé le target, encore ancré au worktree S2 : aucun test de cette invocation n'a
commencé. Aucun processus ne le tenait ; la reprise `RAG3WEAVER_TARGET_REPRENDRE=1` a invalidé les empreintes des
paquets locaux par la garde existante, en conservant les dépendances. Les témoins sont rejoués dans la passe
avec l'ancrage S3. La lib est l'identifiant figé de `lib-des-passes` au lancement, pas le lien `courant` plus ancien.

Ne pas déclarer S3 fini ni fermer son ticket avant la fusion réelle et l'information d'arbre principal.
S4 repartira d'un worktree neuf depuis le master qui contient S3 ; aucun routage S4 n'est lancé en parallèle.
