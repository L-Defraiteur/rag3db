# Le site de Luciform Research : l'entrée publique et les comptes

2 décembre 2026, session t0w3r-2. Ce que les lots S2 (la recherche publique) et S3 (la connexion) vont poser dans
rag3weaver, écrit avant le code. La forme du compte est convenue avec arbre principal, le même jour, pour qu'il n'y ait
**qu'un seul modèle de compte** pour le site et pour la console de nect4r. S1, le front statique, est sur le `main` de
`luciformresearch-site` (8471cbb).

## 1. L'entrée publique de l'hôte (S2)

Aujourd'hui, toute requête à l'hôte porte le jeton local (`Authorization: Bearer`), sauf `GET /sante` et l'IDE, qui a
sa propre porte. L'entrée publique est **une troisième porte**, à part, sur le modèle de l'IDE.

- **Un module à elle** (`public_entry`), avec `est_a_lui(path)` pour `/public/…` et `/auth/…`. Elle est servie avant
  le contrôle du jeton local, et ne donne accès à aucune autre route : `/call`, `/backend/*` et `/ide/*` gardent leur
  porte.
- **Absente sans sa table.** Une table déclarée, `public.json`, nommée par la configuration de l'hôte. Sans elle,
  `/public/*` et `/auth/*` répondent 404 (« entrée publique non déclarée »), comme le demande le ticket des trois
  bornes. Ce qu'elle déclare :
  - `cors_origins` : les origines du front (`https://www.luciformresearch.com`, `https://luciformresearch.com`, les
    aperçus) ;
  - `client_ip` : d'où lire l'adresse du visiteur. Derrière le tunnel, l'hôte ne voit que `127.0.0.1` : l'en-tête
    `CF-Connecting-IP` n'est cru que si la requête vient de la boucle locale et si la table le déclare ;
  - `rate` : le débit par adresse (borne 1), par exemple 30 requêtes par minute, refusé en 429 avant tout travail ;
  - `search` : le manifeste du backend `lr-docs`, son outil de recherche et le nombre de passages rendus.
- **`GET /public/search?q=&lang=`** appelle l'outil de recherche de `lr-docs` par le même chemin que `/call`, sans
  aucun appel de modèle. Il rend `{hits: [{title, page, excerpt}], mode}`, où `mode` vaut `full_text` quand le service
  d'embarquement est absent. C'est la forme qu'attend déjà le front (`lib/api.ts`).
- **CORS** : `Access-Control-Allow-Origin` est l'origine exacte de la requête si elle est déclarée, avec
  `Access-Control-Allow-Credentials: true` et `Vary: Origin`. La requête préalable `OPTIONS` est servie, et une origine
  non déclarée n'a aucun en-tête CORS.
- **`lr-docs`** : un backend du gabarit `notebook`. Une note par section de page, en anglais et en français, avec sa
  page (`/hive/`, `/fr/hive/`…). Elles sont versées depuis les textes du front (`content/*.ts`), et seulement eux :
  jamais une vision ni une page de session.

**Les témoins, vus rouges d'abord** :
- sans `public.json`, `/public/search` rend 404 ;
- avec la table, une recherche rend des passages et leurs pages, et le jeton local n'est pas demandé ;
- `/call` reste refusé sans le jeton, même quand l'entrée publique est déclarée ;
- au-delà du débit, une adresse reçoit 429 avant tout appel de l'outil, et une autre adresse continue ;
- `CF-Connecting-IP` est ignoré quand la requête ne vient pas de la boucle locale ;
- une origine déclarée reçoit ses en-têtes CORS ; une autre n'en reçoit aucun.

## 2. Le compte et la session (S3), la forme convenue

Une **brique générique** de rag3weaver. Le site la prend d'abord ; la console de nect4r la prendra plus tard, à la
place du collage de la clé Admin, qui ne servira plus qu'à créer le premier `owner` d'un tenant.

**Les identifiants** : un préfixe de type, puis un UUID v7 (`acc_…`, `org_…`, `ses_…`, `key_…`). Le préfixe se lit
dans un journal, et v7 se trie dans le temps.

**Le compte (une personne)**
- `id`, stable et interne, jamais l'adresse ;
- `email` (le principal, en minuscules), `display_name`, `locale`, `timezone` ;
- `state` : `active` ou `disabled` ;
- `created_at` et `last_seen_at`, en millisecondes UTC, posés côté serveur.

Chaque identité est rattachée par le couple `(provider, subject)`, jamais par l'adresse : `{provider: "google",
subject, email, email_verified, hd?}`.

**Les appartenances** : `{account_id, org_id, role}`. L'org est le tenant de nect4r, et le site n'en a pas pour
l'instant. Les rôles `owner`, `admin` et `member` valent par org. Un rôle global, `operator`, est réservé à l'équipe de
Luciform Research, à part et audité.

**La session**
- Un cookie `__Host-<nom du produit>` : `Secure`, `HttpOnly`, `Path=/`, sans `Domain`, donc limité à l'hôte qui le
  pose. Sa valeur est un aléa de 256 bits en base64url, et **le serveur n'en garde que le SHA-256**.
- La fiche : `{id, token_hash, account_id, created_at, last_seen_at, expires_at, idle_expires_at, user_agent,
  revoked_at?}`.
- **Ce qui est réglé par produit, dans `auth.json`** :

  | Produit | Cookie | Durée absolue | Inactivité | SameSite |
  |---|---|---|---|---|
  | le site | `__Host-lr_session` | 30 jours | 7 jours | `Lax` |
  | la console de nect4r | `__Host-nect4r_console` | 12 heures | 2 heures | `Strict` (on n'y arrive jamais par un lien tiers) |

- On peut révoquer la session courante, toutes celles du compte, ou une session nommée.
- L'en-tête `Origin` est contrôlé contre la liste blanche sur toute méthode qui écrit.

**OIDC** : Google d'abord, d'autres fournisseurs déclarables.
- Le code d'autorisation, avec PKCE S256, côté serveur.
- Un cookie transitoire `__Host-…_oidc`, signé HMAC par une clé du coffre, porte `state`, `nonce`, le vérificateur et
  `return_to`, pour 10 minutes.
- Le `id_token` est vérifié : signature contre les clés publiées, `iss`, `aud`, `exp`, `nonce` et `email_verified`.
- `return_to` n'est suivi que vers une origine déclarée.

**Les routes**, absentes sans `auth.json` :
- `GET /auth/google/start?return_to=` et `GET /auth/google/callback` ;
- `POST /auth/logout` et `POST /auth/logout-all` ;
- `GET /auth/me`, qui rend `{account: {id, email, display_name, locale}, session: {created_at, expires_at}}` ;
- `GET /auth/sessions` et `DELETE /auth/sessions/{id}`.

**`auth.json`** déclare :
- les fournisseurs (`google: {client_id, client_secret: "secret://…", redirect_uri, allowed_hd?}`) ;
- `return_to_origins` et `cors_origins` ;
- le cookie et ses durées.

Le secret est une référence au coffre, jamais une valeur.

**Les bases** : chaque produit garde ses comptes, avec le même schéma et la même brique. nect4r se vend seul et isole
ses tenants. Un compte commun aux produits passerait plus tard par OIDC (le site comme fournisseur), jamais par une base
partagée.

**Le stockage** : un backend rag3db déclaré `accounts`, avec les entités `Account`, `Identity`, `Session` et
`Membership`.

**Les témoins de S3** passent par un faux fournisseur OIDC : ses clés, son jeton signé, un `nonce` faux, un `aud`
faux, un jeton expiré, un `return_to` hors de la liste. Aucun appel à Google dans les témoins. L'essai réel demande
le secret du client, que Lucie crée le jour venu.
