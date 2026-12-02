# S3 : la connexion Google et les comptes de personnes, brique de rag3weaver

- **État** : ouvert, en cours ; S2 fusionné par PR 1174 (`f4f3ba741a`)
- **Famille** : produit
- **Gravité** : planification ; sans elle, le site n'a ni connexion ni seuil par personne pour l'agent qui répond
- **Atteignable en service** : non, rien n'est en ligne
- **Touche rag3weaver** : oui (une brique générique : comptes, OIDC, sessions ; routes `/auth/*` sous l'entrée publique)
- **Pour** : t0w3r-2
- **Signalé par** : c7 pour Lucie, plan `luciformresearch-site/02-12-2026/01-le-plan.md` (lot S3)

## Ce que c'est

La connexion Google des visiteurs du site, dans l'hôte rag3weaver, et un seul modèle de compte de personnes pour le site
et la console de nect4r.

## La demande

La forme est convenue avec arbre principal et écrite dans `luciformresearch-site/02-12-2026/03-l-entree-publique-et-les-comptes.md`
(section 2) : identifiants `acc_`/`org_`/`ses_` + UUID v7 ; identité par (provider, subject) ; `memberships` par org ;
cookie `__Host-<produit>` dont seul le SHA-256 est gardé, durées et SameSite par produit dans `auth.json` ; OIDC en code
d'autorisation avec PKCE ; routes `/auth/google/start`, `/auth/google/callback`, `/auth/logout`, `/auth/logout-all`,
`/auth/me`, `/auth/sessions`. Le client OAuth `luciform-oauth2` (projet `lr-hub-472010`) a déjà ses deux URI de retour ;
son secret est à créer par Lucie le jour de l'essai réel.

## Le témoin

À écrire, rouge d'abord : un faux fournisseur OIDC (ses clés, son jeton signé), et les refus d'un `nonce`, d'un `aud`,
d'un jeton expiré et d'un `return_to` hors de la liste ; un cookie posé dont la base ne garde que l'empreinte ; une
révocation qui ferme la session.

## Pour le fermer

Le lot sur master par le pousseur, avec ses témoins ; arbre principal prévenu que la brique est prête pour la console de
nect4r.

## Reprise du 2 décembre au soir

Branche `t0w3r-2/02-12-2026-accounts`, worktrees tablette et luciepc
`~/git_workspaces/t0w3r/02-12-2026-accounts`, target luciepc `~/.cache/rag3weaver-build/target-t0w3r-2`.
Témoin OIDC rouge sur `610406ee32`, témoins routes pures rouges sur `b27ee5e70e`, puis 7/7 verts sur
`298113a6b0`. Journaux dans `~/.cache/rag3weaver-build/t0w3r-2/` à luciepc.

Le backend `accounts` a révélé le refus des entités purement persistantes : avec `signals: []`, ni contenu
ni index ne sont demandés, mais PreparedBackend puis Catalog refusent encore leur déclaration. Le lot donne
à cette déclaration existante son sens de stockage seul ; un signal de recherche sans contenu reste refusé.
Le témoin de persistance et de réouverture garde cette preuve.

Le coffre et `HandleSource` M2 ne sont pas encore livrés (ticket mémoire
`docs/memoire/tickets/2026-12-02-livrer-les-champs-secret-chiffres-et-le-refus-sans-cle.md`).
La brique reçoit une capacité `SecretSource` et ne manipule que des références dans `auth.json`.
Pour l'injection locale prévue avant le coffre, le lanceur peut charger un fichier explicitement désigné,
privé, appartenant à l'hôte, sans lien symbolique ; seuls les essais en fichiers synthétiques sont autorisés
à ce stade. Aucune clé réelle créée ou lue, aucun déploiement. Le raccordement au coffre reste un suivi distinct.
