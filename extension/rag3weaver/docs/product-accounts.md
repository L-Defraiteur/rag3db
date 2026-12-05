# Les comptes de produits et l'entrée publique

Le code des comptes vit dans la crate `rag3weaver-accounts` ([`accounts/`](../accounts/README.md)), sans base ni
serveur HTTP : un produit qui n'est pas un hôte rag3weaver la monte seule. rag3weaver la réexporte sous
`rag3weaver::accounts` et y ajoute le dépôt sur une base rag3db (`BackendAccounts`) et `accounts::load`.

L'hôte public sert les routes de comptes OIDC d'un produit sans demander son jeton local. Activer la table
publique existante avec `RAG3WEAVER_PUBLIC_TABLE`, puis y ajouter `"auth": "auth.json"` ; le chemin est relatif
à cette table. Sans `auth`, `/auth/*` reste absent. Une politique déclarée invalide ou des identifiants
indisponibles refusent le démarrage, plutôt que d'ouvrir une entrée partiellement configurée.

Le débit par adresse et les places de l'entrée publique s'appliquent aussi aux comptes. Les routes privées,
comme `/call`, `/backend/*`, `/etat` et `/ide/*`, gardent leurs propres contrôles d'accès.

Exemple de `auth.json` — une configuration, pas une commande de déploiement :

```json
{
  "accounts_manifest": "accounts/backend.json",
  "providers": {
    "google": {
      "issuer": "https://accounts.google.com",
      "client_id": "YOUR_CLIENT_ID",
      "client_secret": "secret://lr-site/google-oauth/client_secret",
      "authorization_endpoint": "https://accounts.google.com/o/oauth2/v2/auth",
      "token_endpoint": "https://oauth2.googleapis.com/token",
      "jwks_uri": "https://www.googleapis.com/oauth2/v3/certs",
      "redirect_uri": "https://api.example.com/auth/google/callback",
      "algorithm": "RS256"
    }
  },
  "return_to_origins": ["https://www.example.com"],
  "cors_origins": ["https://www.example.com"],
  "cookie": "__Host-product_session",
  "absolute_seconds": 2592000,
  "idle_seconds": 604800,
  "same_site": "Lax",
  "signing_key": "secret://lr-site/prod/oidc-cookie-key"
}
```

Instancier le [gabarit `accounts`](../templates/backends/accounts/README.md) par le mécanisme habituel.
Chaque produit a sa propre base. Les adresses de fournisseurs sont explicitement déclarées en HTTPS ; HTTP
n'est accepté que sur une boucle locale explicitement configurée, pour le développement : `localhost`, les noms
sous `.localhost` (RFC 6761, par exemple `http://nect4r.localhost:8766`, un sous-domaine par produit comme en
production) et les adresses IP de boucle locale. Les origines sont
exactes. `allowed_hd` permet de limiter un fournisseur à un domaine hébergé vérifié. Chaque fournisseur fixe
son algorithme (`RS256` ou `ES256`). L'émetteur est comparé exactement ; l'exemple accepte l'émetteur Google
moderne avec HTTPS.

Les identifiants passent par la capacité `accounts::SecretSource`. En attendant la source commune du coffre,
l'hôte peut charger le fichier explicitement désigné par `RAG3WEAVER_AUTH_SECRET_FILE` : un objet JSON qui
associe les références à leurs valeurs, dans un fichier régulier, possédé par l'utilisateur de l'hôte,
sans droits de groupe/autres ni lien symbolique final. Cet adaptateur local est limité à Unix et charge les
valeurs une fois au démarrage. Il ne les crée, affiche, migre ou tourne pas. Ce fichier est hors dépôt,
fourni par la personne qui exploite l'hôte. Aucune valeur dans `auth.json`, une ligne de commande, un journal,
une conversation ou un fichier suivi. Un hôte embarqué peut fournir sa propre `SecretSource`.

| Méthode | Route | Rôle |
| --- | --- | --- |
| GET | `/auth/{provider}/start?return_to=…` | Commencer le code d'autorisation avec PKCE S256 |
| GET | `/auth/{provider}/callback` | Vérifier le retour signé, échanger le code, vérifier le jeton et créer la session |
| GET | `/auth/me` | Compte courant et expiration de la session |
| GET | `/auth/sessions` | Sessions actives du compte, sans valeur de cookie ni empreinte |
| DELETE | `/auth/sessions/{id}` | Révoquer seulement une session appartenant au compte |
| POST | `/auth/logout` | Révoquer la session courante et expirer son cookie |
| POST | `/auth/logout-all` | Révoquer les sessions du compte et expirer le cookie courant |

Toute écriture exige un `Origin` de la liste déclarée. Les cookies sont `__Host-`, `Secure`, `HttpOnly`,
`Path=/`, sans `Domain` ; la politique de session choisit `Lax` ou `Strict`. Le cookie OIDC transitoire,
valable dix minutes, reste `Lax` pour revenir du fournisseur. Un état signé est consommé une seule fois,
avant l'échange du code. Les tentatives en attente sont bornées en mémoire et disparaissent au redémarrage :
une connexion interrompue doit recommencer. Les sessions persistent, ne gardent que le SHA-256 d'un aléa de
256 bits et utilisent les millisecondes UTC du serveur.

Les jetons d'identité sont vérifiés localement avec les JWK du fournisseur déclaré : signature, algorithme
fixé, émetteur, audience et partie autorisée, expiration, date d'émission, début de validité éventuel, nonce
et adresse vérifiée. Les échanges sont bornés à dix secondes et 256 Kio, sans redirection. Aucun jeton
d'accès ou de renouvellement n'est conservé. Les témoins utilisent un faux fournisseur local et des
identifiants synthétiques ; ils n'appellent pas Google.

Références : [OpenID Connect Core](https://openid.net/specs/openid-connect-core-1_0.html#IDTokenValidation)
et [référence OIDC Google](https://developers.google.com/identity/openid-connect/reference).
