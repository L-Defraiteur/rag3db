# Le site de Luciform Research : ce qui est prêt

2 décembre 2026, session t0w3r-2. Ce que c7 a posé avec Lucie après `01-le-plan.md`. Aucun secret n'a été vu. Le
choix de l'hébergement attend la mise en ligne : Lucie tranchera alors.

## 1. La connexion Google

- **Le projet GCP** : « LR Hub » (`lr-hub-472010`), sur le compte `luciformresearch.com`.
- **Le client OAuth** : le client Web existant `luciform-oauth2` est réutilisé
  (`1018043213126-v9shcp2dcdt721a5j7b86mlbr14972ib.apps.googleusercontent.com` ; un identifiant de client est public
  par nature, il passe dans chaque adresse de connexion). Les deux URI de retour du plan y sont ajoutées :
  - `https://api.luciformresearch.com/auth/google/callback`
  - `http://localhost:7970/auth/google/callback`
- **L'écran de consentement** s'appelle désormais « Luciform Research », avec le domaine autorisé
  `luciformresearch.com`. Il est **encore à l'état Test** : seuls les testeurs inscrits peuvent se connecter. Le passer
  « En production » demande d'abord les pages `/privacy` et `/legal` en ligne.
- **Le secret** sera créé par Lucie (« Add secret ») le jour où l'hôte en aura besoin, c'est-à-dire pour l'essai réel
  du lot S3. Je le dirai à c7. Jusque-là, les témoins de S3 tournent contre un faux fournisseur OIDC.
- Dans la déclaration de l'hôte, l'identifiant du client et l'adresse de retour sont des valeurs ; le secret est une
  référence au coffre (`secret://lr-site/google-oauth/client_secret`), jamais une valeur.

## 2. Les courriels

**L'envoi**
- Un compte de service dédié, `luciform-mail@lr-hub-472010.iam.gserviceaccount.com`, sans aucun rôle GCP. Il a
  **seulement** la délégation Workspace `gmail.send`.
- Sa clé sera créée par Lucie le moment venu. Sans clé, l'hôte ne peut pas signer l'assertion de la délégation : il
  faudrait sinon un droit `iam.serviceAccounts.signJwt` donné à une autre identité. La clé reste donc la voie prévue,
  rangée au coffre.
- Ce que fait notre code :
  - il **n'envoie que depuis une liste déclarée** d'adresses (par exemple `bonjour@luciformresearch.com`) : une
    adresse absente de la liste est refusée avant tout appel ;
  - il applique **un quota** par jour et par destinataire, déclaré ;
  - il garde **une trace** de chaque envoi (qui l'a demandé, quel agent, quel modèle de message), sans le corps si la
    table le dit.
- Dans le plan, le lot S4 garde les messages de contact dans `lr-contact`. L'avis à Lucie par courriel s'ajoute quand
  la clé existe : sans elle, l'envoi est simplement éteint, et c'est dit.

**La réception**, sans aucune lecture de Gmail
- Jamais de droit de lecture par délégation : il vaudrait pour toutes les boîtes du domaine.
- Un sous-domaine, `agents.luciformresearch.com`, en **Cloudflare Email Routing** vers notre backend. Email Routing
  fait suivre vers une adresse vérifiée ou vers un Worker de courriel. Pour atteindre l'hôte, c'est un petit Worker
  qui poste le message à une route de l'hôte (par exemple `POST /inbound/email`), signée par un secret partagé. Ce
  Worker est à écrire, et il demande le droit Workers sur le jeton ou une création par Lucie. **À vérifier** : les
  limites d'Email Routing et des Workers gratuits pour ce volume.

## 3. Cloudflare

- Un jeton limité, `t0w3r-dns-tunnel` (DNS de `luciformresearch.com` et Tunnels, 90 jours), préparé ; **à créer par
  Lucie**, puis rangé dans `~/.vault/cloudflare-t0w3r.env` à luciepc.
- Il suffit pour `api.luciformresearch.com` (tunnel et CNAME). Cloudflare Pages et le Worker de courriel demanderont
  d'autres droits, ou une création par Lucie, le jour venu.

## 4. Ce qui commence

Les lots S1 à S4 du plan, sans rien de payant ni de public :

- **S1** : le front statique, dans le dépôt `luciformresearch-site` ;
- **S2** : `lr-docs` et la recherche publique ;
- **S3** : la connexion Google dans l'hôte ;
- **S4** : le contact.

Les lots S2 à S4 touchent rag3weaver : ils passent par le pousseur, avec un témoin vu rouge avant le correctif.
