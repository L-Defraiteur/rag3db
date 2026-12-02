# Le site de Luciform Research : le plan

2 décembre 2026, session t0w3r-2, à la demande de c7 pour Lucie. Il s'agit de refaire le site de Luciform Research
pour qu'il parle de nos produits, et seulement d'eux. Le site a un backend rag3weaver, et c'est notre première vraie mise
en service. Le dépôt est privé et vide : https://github.com/L-Defraiteur/luciformresearch-site (`gh` depuis luciepc
seulement).

**Ce qui a été lu**
- L'ancien site, à luciepc, dans `~/LR_CodeRag/ragforge/packages/luciform-hub`, **en lecture seule**. C'est un
  Next.js 16 sur Vercel (région fra1) pour `www.luciformresearch.com`, dont le chat relayait un agent Python. Rien de
  son contenu n'est repris (ni CV, ni anciens projets) ; son Supabase est abandonné (décision de Lucie, 2 décembre).
- La vision `extension/rag3weaver/visions/2026-11-30-les-couches-de-produits-et-les-formules.md`.
- Les logos (`visions/logos/nect4r.png`, `t0w3r.png`) et les maquettes de nect4r et de t0w3r (deux toiles privées).
- Le ticket `docs/rag3weaver-archi/tickets/2026-12-02-entree-publique-les-trois-bornes.md`.
- La phase 0 de t0w3r (`docs/t0w3r/02-12-2026/02-la-phase-0-nous-d-abord.md`) et son étude (`03-l-etude-de-la-phase-0.md`).

**Rien n'est créé, mis en ligne ni payé** sans l'accord de Lucie, et c'est elle qui crée les clés.

## En bref

| Question | Réponse proposée |
|---|---|
| Contenu | les produits seulement : la ruche (rag3weaver), nect4r, t0w3r, lucivy ; anglais par défaut, français en `/fr` |
| Front | des pages statiques (Next.js en export statique, React, Tailwind, shadcn/ui, lucide), polices Fontsource, **rien chargé chez un tiers, aucune télémétrie** |
| Où servir le front | **Cloudflare Pages** (gratuit), parce que Vercel Hobby interdit l'usage commercial |
| Backend | un hôte rag3weaver qui fait quatre choses : la recherche dans nos docs (sans modèle), le contact, la connexion Google, et plus tard un agent qui répond (sous les trois bornes) |
| Connexion | **l'OIDC de Google directement dans l'hôte** ; Cloudflare Access seulement pour nos accès internes |
| Hébergement de l'hôte | **OVHcloud VPS-1, ~4,84 € HT par mois** sauvegarde comprise, en France (Gravelines ou Strasbourg) |
| Entrée | `api.luciformresearch.com` par un tunnel Cloudflare, aucun port ouvert ; les embeddings restent à luciepc, par Tailscale |

## 1. Les pages et leur contenu

Le ton et l'identité viennent des maquettes : Bricolage Grotesque pour les titres, IBM Plex Sans et Mono pour le
texte, l'ambre de nect4r. Chaque produit garde sa couleur (le sombre de t0w3r, le clair de nect4r).

| Page | Contenu | Source |
|---|---|---|
| `/` | Luciform Research en une phrase, le leitmotiv (« Become the hive mind. Control entire swarms of agents. »), les quatre produits en cartes, et une case « Ask about our products » (la recherche) | AGENTS.md, la vision |
| `/hive` | la ruche et rag3weaver : les essaims d'agents, l'IDE, la mémoire, les rendez-vous ; ce qui est fait aujourd'hui (le README de rag3weaver et ses captures) ; les formules | la vision (« Les couches », « Les formules »), le README |
| `/nect4r` | la passerelle d'inférence : « A nectar for you to retrieve. Every token, accounted for. » ; coût par tâche, sessions, trace, mémoire en outils, MCP | la maquette de nect4r, la vision |
| `/t0w3r` | l'infrastructure tenue par des agents : plan joué à vide, carte d'accord, retour en arrière ; marqué **« coming later »** (c'est le troisième produit à venir dans l'ordre des revenus) | la maquette de t0w3r, `00-l-etude.md` |
| `/lucivy` | le moteur plein texte **open source** : ce qu'il fait, l'installation (crates.io, PyPI, npm), le dépôt | le README de lucivy |
| `/licenses` | lucivy est open source ; rag3db et rag3weaver sont **à source disponible** (LRSL), jamais « open source » ; le seuil et la licence commerciale | la vision (« Les licences ») |
| `/contact` | le formulaire (section 4) | — |
| `/legal`, `/privacy` | les mentions légales (obligatoires en France : l'éditeur, l'hébergeur) et la politique de confidentialité (demandée aussi par l'écran de consentement de Google) | **à fournir par Lucie** |
| `/fr/…` | les mêmes pages en français | — |

**À décider par Lucie** : afficher les prix de la vision, qui sont des ordres de grandeur (~250 € par mois pour la ruche
sans inférence, ~6 000 € pour la ruche gérée), ou bien « contact us » ? On n'affiche nulle part un chiffre inventé : un
prix non décidé reste « contact us ».

## 2. La pile du front

- **Next.js en export statique** (`output: 'export'`), React, Tailwind, shadcn/ui et lucide. C'est la pile de l'IDE
  (règle de Lucie du 25 octobre), et Lucie connaît Next. Il n'y a pas de serveur Node : toutes les pages sont
  statiques, et ce qui est dynamique appelle l'API.
- **Deux langues** par des routes : `/` en anglais et `/fr/…` en français, générées toutes les deux au build, avec un
  sélecteur de langue et `hreflang`. Un export statique n'a pas de middleware, donc pas de redirection selon le
  navigateur.
- **Les polices servies par le site**, depuis les paquets `@fontsource/bricolage-grotesque`, `@fontsource/ibm-plex-sans`
  et `@fontsource/ibm-plex-mono` (licence OFL) : pas de Google Fonts.
- **Aucune télémétrie** :
  - ni Vercel Analytics ni Speed Insights, aucun script d'analyse ;
  - `NEXT_TELEMETRY_DISABLED=1` au build ;
  - pas d'image ni de vidéo chez un tiers ;
  - une en-tête CSP : `default-src 'self'; connect-src 'self' https://api.luciformresearch.com; img-src 'self' data:;
    frame-ancestors 'none'`.

  Un contrôle au build échoue si une page référence une adresse externe hors de la liste blanche, liens sortants
  exceptés. L'hébergeur garde ses propres journaux d'accès : c'est de l'hébergement, et nous ne les lisons pas.
- **Où servir le front** :
  - **Vercel** : le plan Hobby est réservé à un usage « personnel ou non commercial », et tout usage commercial
    demande Pro (20 $ par membre et par mois). Sources : https://vercel.com/docs/limits/fair-use-guidelines et
    https://vercel.com/terms . Un site d'entreprise qui vend des produits est commercial.
  - **Cloudflare Pages** : gratuit, 500 builds par mois, des aperçus par branche, des domaines personnalisés.
    https://developers.cloudflare.com/pages/platform/limits . La zone `luciformresearch.com` est déjà chez Cloudflare
    (l'ancien `supabase.luciformresearch.com` passait par un tunnel Cloudflare). Ses conditions sur l'usage commercial
    du gratuit n'ont pas été lues : **à vérifier**.
  - **Recommandation** : Cloudflare Pages. À défaut, servir les fichiers statiques depuis le VPS de l'hôte, derrière le
    même tunnel (0 € de plus, mais sans CDN). Vercel Pro seulement si Lucie y tient.

## 3. Le backend : un hôte rag3weaver

Un hôte rag3weaver (`rag3weaver-backend daemon`) sur le VPS, joint par `api.luciformresearch.com`. Il porte quatre
backends déclarés.

| Backend | Gabarit | Ce qu'il garde |
|---|---|---|
| `lr-docs` | `notebook` (des notes, BM25 + vecteurs, bge-m3) | les textes **publics** des produits : les pages du site, les README publics de rag3weaver et de lucivy. **Jamais** les visions internes ni les docs de session |
| `lr-contact` | `notebook`, cycle de vie `reçu → lu → répondu` | les messages du formulaire |
| `lr-accounts` | à écrire (personne : `sub` Google, adresse, nom, dates) | les comptes des visiteurs, la base des comptes de personnes de nect4r |
| (le registre de dépense) | `usage_ledger`, qui existe | ce que coûte l'agent qui répond |

**Les routes publiques** (sous `/public/` et `/auth/`, à écrire dans l'hôte, une par lot) :

| Route | Qui | Ce qu'elle fait | Bornes |
|---|---|---|---|
| `GET /public/search?q=&lang=` | tout le monde | une recherche dans `lr-docs` qui renvoie des passages et leurs pages. **Aucun appel de modèle.** Plein texte seul si luciepc est éteinte, et la réponse le dit | débit par IP (borne 1) |
| `POST /public/contact` | tout le monde, plus vite si connecté | enregistre un message ; un visiteur non connecté passe par un défi léger côté serveur (un jeton à usage unique et un délai minimum), sans captcha d'un tiers | débit par IP et par compte |
| `GET /auth/google/start`, `GET /auth/google/callback`, `POST /auth/logout`, `GET /auth/me` | tout le monde | la connexion Google (section 5) | débit par IP |
| `POST /public/ask` | **connecté seulement** | un agent répond à partir de `lr-docs`, cite ses sources et dit quand il ne sait pas | **les trois bornes** : débit par IP, seuil par personne et par jour, seuil global par jour |

**Les messages de contact** : Lucie les lit dans l'IDE (« Depuis ta dernière visite » et le rapport du matin). Les
recevoir aussi par courriel demande un compte d'envoi (SMTP), donc une décision de Lucie. Ce sera plus tard.

**L'agent qui répond** n'ouvre qu'après le ticket des trois bornes, côté archi : sans elles, n'importe qui dépense sur
nos modèles. Le modèle est Gemini (règle de Lucie : Gemini pour le produit). Le seuil global par jour est à fixer par
Lucie, par exemple 1 $ par jour, soit au plus ~30 $ par mois. Le seuil par personne est par exemple de 0,10 $.

**La règle de l'entrée publique** : sa table déclarée (`templates/billing/public.json`) doit exister, sinon l'hôte
refuse d'ouvrir `/public/ask`. La recherche et le contact ne coûtent aucun appel de modèle, seulement le débit par IP :
ils peuvent ouvrir avant l'agent.

## 4. La connexion : l'OIDC de Google dans l'hôte

Décision de Lucie, le 2 décembre : l'OIDC de Google directement dans le backend, gratuit et sans limite, avec des
comptes gardés par nous. C'est la base des comptes de personnes de nect4r. Cloudflare Access sert seulement à nos
accès internes (hôtes de démo, console d'administration).

**Le flux** : le code d'autorisation avec PKCE, côté serveur.
1. Le navigateur va sur `https://api.luciformresearch.com/auth/google/start?return_to=<page>`. L'hôte crée `state`,
   `nonce` et le vérificateur PKCE, les garde dans un cookie signé de courte durée, et redirige vers Google, avec les
   portées `openid email profile`.
2. Google renvoie vers `https://api.luciformresearch.com/auth/google/callback`. L'hôte échange le code, puis vérifie le
   `id_token` : signature contre les clés publiées par Google, `iss`, `aud`, `exp`, `nonce`, et `email_verified`.
3. L'hôte crée ou met à jour le compte dans `lr-accounts` (clé : `sub`, jamais l'adresse), pose un cookie de session
   (`HttpOnly`, `Secure`, `SameSite=Lax`, signé par une clé du coffre) et renvoie vers `return_to`.
4. `return_to` n'est suivi que s'il est dans une liste blanche : `https://www.luciformresearch.com`,
   `https://luciformresearch.com` et les aperçus du projet Pages. Toute autre valeur renvoie à l'accueil.

`api.` et `www.` sont du même site (même domaine enregistré) : le cookie suit les appels `fetch(…, {credentials:
'include'})` du front. L'hôte répond en CORS à ces seules origines.

**Le domaine** : `luciformresearch.com`. L'ancien site s'y servait déjà (`metadataBase` :
`https://www.luciformresearch.com`).

**Les URI de retour exactes**, à déclarer dans le client OAuth :
- `https://api.luciformresearch.com/auth/google/callback` (la production) ;
- `http://localhost:7970/auth/google/callback` (le développement local ; Google accepte `http` sur `localhost`).

Les aperçus du front n'ont pas besoin d'URI à eux : la connexion passe toujours par l'hôte, qui renvoie vers l'aperçu
après vérification de la liste blanche. **Les origines JavaScript autorisées** sont inutiles, car le flux est côté
serveur.

**Ce que Lucie crée dans la console Google** (c7 l'y guide ; le secret va au coffre `.vault/`, jamais dans une
conversation). La console regroupe ces réglages sous « Google Auth Platform ».
1. **Un projet** pour le site (par exemple `luciformresearch-site`), ou celui de l'ancien client OAuth.
2. **L'écran de consentement** (Branding, Audience) :
   - le type « Externe » ;
   - le nom de l'application (« Luciform Research ») et une adresse d'assistance ;
   - le domaine autorisé `luciformresearch.com` ;
   - la page d'accueil `https://www.luciformresearch.com`, la politique de confidentialité
     `https://www.luciformresearch.com/privacy` et les conditions `https://www.luciformresearch.com/legal` (ces pages
     doivent exister avant la publication) ;
   - les portées `openid`, `email` et `profile` seulement ;
   - l'état de publication **« En production »**, car en « Test » seuls les testeurs inscrits peuvent se connecter.
3. **Le client OAuth**, de type « Application Web », nommé par exemple `lr-site-host`, avec les deux URI de retour
   ci-dessus et aucune origine JavaScript. Lucie note l'identifiant du client et range le secret au coffre.
4. **La vérification** : avec les seules portées non sensibles, la vérification complète n'est pas obligatoire. Pour
   que le nom et le logo s'affichent, il faut une « vérification de marque » plus légère, de 2 à 3 jours ouvrés, qui
   vérifie les domaines. https://support.google.com/cloud/answer/13463073 ,
   https://developers.google.com/identity/protocols/oauth2/production-readiness/brand-verification .
   **Recommandation** : pas de logo au début, la marque ensuite.

## 5. L'hébergement de l'hôte : comparaison et choix

Les besoins : une seule machine, 2 vCPU, 2 à 4 Go de RAM, 20 à 40 Go de disque **local** (rag3db veut un vrai disque
et un seul écrivain), une sauvegarde quotidienne et peu de trafic. Prix hors TVA, relevés le 2 décembre 2026.

| Offre | vCPU | RAM | Disque | IPv4 | Sauvegarde | Total par mois | Lieu |
|---|---|---|---|---|---|---|---|
| **OVHcloud VPS-1** | 2 | 4 Go | 40 Go NVMe local | comprise | quotidienne, 0,35 € | **4,84 €** (4,16 € sur 12 mois) | Gravelines, Strasbourg, Roubaix… |
| Hetzner CX23 | 2 | 4 Go | 40 Go NVMe | comprise | +20 % | 7,09 €, **indisponible à la commande** | Falkenstein, Nuremberg, Helsinki |
| Netcup VPS 500 | 2 | 4 Go | 64 Go | ? | instantanés seulement | ~8 € (12 mois) | Nuremberg, Vienne, Amsterdam |
| Scaleway DEV1-S | 2 | 2 Go | 20 Go local | 3,65 € | instantanés à faire soi-même, 0,72 € | ~11,64 € | Paris, Amsterdam, Varsovie |
| Google Cloud e2-small | 2 (partagés) | 2 Go | 10 Go pd-balanced | 3,65 $ | instantanés ~0,25 $ | **~18,35 $** | Saint-Ghislain (europe-west1) |
| Google Cloud e2-micro gratuit | 2 (partagés) | 1 Go | 30 Go | 3,65 $ | — | ~3,65 $ | **États-Unis seulement** |
| Google Cloud Run | — | — | **pas de disque persistant** | — | — | ne convient pas | — |

Sources :
- OVH : le catalogue public de commande, https://eu.api.ovh.com/1.0/order/catalog/public/vps?ovhSubsidiary=FR , et
  https://www.ovhcloud.com/en-ie/vps/
- Hetzner : https://www.hetzner.com/cloud/cost-optimized
- Netcup : https://www.netcup.com/en/server/vps
- Scaleway : son catalogue public,
  https://api.scaleway.com/product-catalog/v2alpha1/public-catalog/products?page_size=1000 , et la hausse du
  1er juin 2026, https://www.scaleway.com/en/blog/a-transparent-update-on-scaleway-pricing/
- Google Cloud :
  - le niveau gratuit : https://docs.cloud.google.com/free/docs/free-cloud-features
  - le prix des VM vient d'un miroir tiers, https://gcloud-compute.com/e2-small.html , car la table officielle ne se
    lit pas sans JavaScript
  - l'IPv4 : https://cloud.google.com/vpc/network-pricing
  - le disque : https://cloud.google.com/compute/disks-image-pricing
  - les volumes de Cloud Run (mémoire, Cloud Storage FUSE, NFS, aucun disque bloc) :
    https://docs.cloud.google.com/run/docs/reference/rest/v1/Volume

**Ce qui reste gratuit sur l'offre Google Cloud de Lucie** :
- le niveau « toujours gratuit » : une e2-micro, mais **seulement** dans trois régions des États-Unis, avec 30 Go de
  disque standard, et l'IPv4 reste payante ;
- le crédit d'essai de 300 $ sur 90 jours, pour un compte neuf seulement.

**Le choix : OVHcloud VPS-1**, en France, pour ces raisons :
- c'est **le moins cher qui convient** (~4,84 € HT, ~5,81 € TTC par mois) : 4 Go de RAM et un disque NVMe local, ce
  que rag3db demande, avec l'IPv4, une sauvegarde quotidienne et un trafic illimité ;
- c'est **un hébergeur français**, en France, pour un site français ;
- c'est **une machine par SSH**, exactement la cible de t0w3r v1 et de sa phase 0 : la mise en service du site devient
  le premier vrai cas de t0w3r (relevé, plan joué à vide, carte, retour) ;
- **Google Cloud coûte presque quatre fois plus cher** en Europe (e2-small, ~18 $) : son niveau gratuit est aux
  États-Unis, avec 1 Go de RAM. Cloud Run ne garantit pas un seul écrivain (il peut dépasser `max-instances` pendant un
  déploiement : https://docs.cloud.google.com/run/docs/configuring/max-instances-limits) et n'a pas de disque bloc ;
- **Hetzner** serait le second choix, mais ses petites offres ne se commandent pas aujourd'hui et ses prix ont monté
  deux fois en 2026.

**À vérifier au panier**, par Lucie : que la sauvegarde à 0,35 € est bien comprise ou obligatoire, et le centre de
données. Gravelines est proposé.

**Le coût mensuel du site entier**

| Poste | Prix |
|---|---|
| VPS-1 avec sauvegarde | ~4,84 € HT |
| Domaine | déjà payé |
| Cloudflare (zone, tunnel, Pages) | 0 € |
| Embeddings (luciepc) | 0 € de plus |
| L'agent qui répond | plafonné par le seuil global, par exemple ≤ 30 $ par mois à 1 $ par jour |
| Tailscale | 0 € en Personal, **mais** Personal est « non commercial » (étude 03) ; Standard coûte 8 $ par utilisateur et par mois. **À trancher par Lucie** |

**Un total d'environ 5 € par mois** avant l'agent qui répond. Il monte à ~13 € si Tailscale passe en Standard.

## 6. La mise en service, et les deux réseaux

- **L'entrée** : `cloudflared` sur le VPS, en tunnel géré à distance. `api.luciformresearch.com` est créé par l'API (le
  jeton est limité à la zone, voir l'étude 03), sans aucun port entrant ouvert. Le pare-feu d'OVH ne laisse que le SSH,
  ou rien si le SSH passe par Tailscale.
- **Les embeddings** : le VPS rejoint le tailnet sous `tag:t0w3r-host`. Une règle d'une ligne lui donne
  `luciepc:7878-7880` en TCP, avec ses tests dans la politique (phase 0 de t0w3r). Quand luciepc est éteinte, la
  recherche reste en plein texte et le dit.
- **Les sauvegardes** : la sauvegarde quotidienne d'OVH (la machine entière), plus une copie de la base rag3db arrêtée
  proprement. Le WAL casse sur un arrêt brutal : la copie se fait par l'arrêt de l'hôte ou par un point de reprise,
  jamais à chaud.
- **Le déploiement** : par t0w3r dès qu'il sait le faire (phase 0, P2), avec le plan joué à vide, une carte d'accord et
  le retour. En attendant, une unité systemd et un binaire posé à la main par Lucie.

## 7. Les lots

| Lot | Contenu | Il faut de Lucie |
|---|---|---|
| S0 | les textes des pages, en anglais et en français, relus par Lucie | ses corrections ; les prix à afficher ou non ; les mentions légales |
| S1 | le front statique dans `luciformresearch-site` : pages, deux langues, polices Fontsource, CSP, contrôle « rien chez un tiers » ; vu en local seulement | rien |
| S2 | `lr-docs` (gabarit notebook) et `GET /public/search`, avec le débit par IP ; témoins en local | rien |
| S3 | la connexion Google dans l'hôte et `lr-accounts` ; témoins avec un faux fournisseur OIDC | le client OAuth (section 4) pour l'essai réel |
| S4 | `POST /public/contact` et `lr-contact`, lus dans l'IDE | plus tard, un compte d'envoi pour les courriels |
| S5 | `POST /public/ask` | **après** le ticket des trois bornes (archi) ; les seuils par jour |
| S6 | la mise en service : le VPS, le tunnel, Tailscale, les sauvegardes, Pages, le domaine ; par t0w3r si P2 est prêt | les comptes, les clés et son accord |

Les lots S1 à S4 se font sans rien de payant ni de public. S6 n'a lieu qu'avec l'accord explicite de Lucie.

## 8. Ce qu'il faut de Lucie

1. **Des décisions** :
   - les prix affichés ou non ;
   - Cloudflare Pages ou Vercel Pro pour le front ;
   - OVHcloud VPS-1 et son centre de données ;
   - Tailscale Personal ou Standard ;
   - le seuil global par jour de l'agent qui répond.
2. **Les mentions légales** : le nom de la structure, son statut, le SIREN, l'adresse, la directrice de la publication.
   Avec l'hébergeur, elles font `/legal` ; `/privacy` dit ce que l'on garde (le compte Google : `sub`, adresse, nom ;
   les messages de contact ; aucune mesure d'audience).
3. **Google** : l'écran de consentement et le client OAuth (section 4), le secret au coffre.
4. **OVHcloud** : la commande du VPS-1 et la clé SSH des agents de t0w3r, ajoutée par elle.
5. **Cloudflare** : l'identifiant du compte, et un jeton limité à la zone `luciformresearch.com` (DNS, Tunnel, Pages
   en écriture).
6. **Tailscale** : une clé d'adhésion étiquetée `tag:t0w3r-host` pour le VPS, et son accord sur la règle d'accès.
7. **GitHub** : rien de plus. Le dépôt existe ; le travail se pousse depuis luciepc.

## Ce qui reste à vérifier

- Les conditions de Cloudflare Pages gratuit pour un usage commercial.
- Le panier d'OVH (sauvegarde comprise ou non) et le stock de Hetzner.
- Que `openid`, `email` et `profile` figurent bien parmi les portées non sensibles dans la console.
- La latence de la recherche par le sens, du VPS à luciepc par Tailscale (mesure de P4 dans la phase 0).
