# Rapport de la session t0w3r-2, le 2 décembre 2026

**Reprise du soir :** S3 est implémenté et déposé au pousseur, lot `site-accounts-s3`, tête
`309d514db4` ; il n'est pas encore fusionné au relevé. Lire d'abord
[le relevé de validation et de dépôt](06-s3-valide-et-depose.md), avec la nouvelle section « Reprendre ».
Le présent rapport garde l'état historique de 18 h 52.

Session ouverte le 2 décembre pour l'étude des outils de t0w3r, puis chargée du site de Luciform Research. Arrêtée à
18 h 52 par la pause générale de Lucie, jusqu'au vendredi 4 décembre au soir. Ce qui concerne t0w3r est ici aussi
(section 1) : les pages de t0w3r appartiennent au dossier de t0w3r-main.

## 1. Ce qui a atterri sur master (rag3db)

| Lot | Contenu | PR |
|---|---|---|
| `t0w3r-etude` | `t0w3r/02-12-2026/00-l-etude.md` : seize outils (PaaS, auto-hébergés, IaC, coffres), cible de la v1 = Docker sur une machine par SSH | 1109 |
| `t0w3r-etude-phase-0` | `t0w3r/02-12-2026/03-l-etude-de-la-phase-0.md` : unités systemd par SSH, Cloudflare Tunnel et Access, Tailscale, clé IAM Scaleway | 1113 |
| `lr-site-plan` | `luciformresearch-site/02-12-2026/01-le-plan.md` : pages, pile, backend, OIDC, hébergement comparé | 1114 |
| `lr-site-pret` | `02-ce-qui-est-pret.md` : client OAuth, compte de courriel, jeton Cloudflare | 1116 |
| `lr-site-comptes` | `03-l-entree-publique-et-les-comptes.md` : l'entrée publique et le modèle de compte convenu avec arbre principal | 1117 |

## 2. Ce qui est en file au pousseur (luciepc)

| Lot | Branche | Tête | Genre | Contenu |
|---|---|---|---|---|
| `public-entry-search` | `public-entry/02-12-2026-search` | `c72354a71d` | rust | S2 : l'entrée publique de l'hôte (`src/public_entry.rs`, `GET /public/search`, gabarit `site-docs`) |
| `logo-rag3weaver` | `logos/02-12-2026-rag3weaver` | `5755c614ad` | scripts | `extension/rag3weaver/visions/logos/rag3weaver.png` et `lucivy.png` |

`public-entry-search` : attestation `check_features` VERT 8/8 sur sa tête, arbre propre, journal à luciepc
`~/.cache/rag3weaver-build/t0w3r-2/check-features-c72354a71d.log`. Témoin
`a_visitor_without_a_token_searches_the_declared_texts_and_reaches_nothing_else`, suite `lib`. Dix témoins (sept purs,
trois par un vrai hôte), les trois derniers vus rouges en 403 avant le branchement ; le journal rouge est gardé à la
tablette, `~/git_workspaces/t0w3r/s2-rouge-avant-branchement.log`. Le pousseur jouera la lib entière, dont le chargement
de chaque gabarit livré (`site-docs` compris), que je n'ai pas joué moi-même.

## 3. Le dépôt du site, `L-Defraiteur/luciformresearch-site` (privé)

Tout est sur `main`, poussé ; dernier commit **`f37b43f`**. Ce qu'il contient :

- **Le site statique** (Next.js en export statique, React, Tailwind, lucide ; polices Fontsource) : 20 pages en anglais
  (`/`) et en français (`/fr/`) — accueil, la ruche, nect4r, t0w3r, lucivy, licences, contact, mentions, confidentialité.
  `noindex` partout tant que rien n'est publié ; CSP dans `public/_headers` (Cloudflare Pages).
- **Chaque produit dans ses couleurs**, jetons clair et sombre dans `app/globals.css` (`[data-product][data-mode]`) ;
  une mini-vue en HTML et CSS par produit, après ses maquettes (« Preview · sample data ») ; une grille de six cartes
  courtes par page ; nect4r présente aussi la vente à vos clients ; lucivy « Open source · MIT », en shards avec score
  fédéré, ses briques de répartition (relecture de la session lucivy contre `v4.6.0`).
- **Le logo de Luciform Research** : le symbole tracé en SVG depuis l'ancien logo (fidélité mesurée), le mot en
  Bricolage Grotesque converti en tracés ; l'en-tête porte le symbole ; l'accueil porte le grand logo avec **le lever de
  soleil** (le demi-soleil sort de derrière la pente, un reflet sur le mot, puis les rayons ; une fois, 1,55 s ; statique
  avec « réduire les animations »), validé par Lucie. Le favicon est le symbole seul (`favicon.svg` qui s'éclaircit sur
  un onglet sombre, PNG de repli, `apple-touch-icon`).
- **Les logos** des quatre produits sur leurs cartes et leurs pages (WebP avec `srcset`), sources dans
  `public/logos/SOURCES.md` et `public/brand/SOURCE.md`.
- **Les contrôles du build** : `npm run build` finit par `scripts/check-no-third-party.mjs` (échoue si une page charge
  quoi que ce soit d'un tiers ; vu rouge sur une copie piégée) ; `npm run check:layout` (`scripts/check-logo-size.mjs`,
  Chromium sans tête, 90 rendus à cinq largeurs) vérifie le logo de l'en-tête à la même place et taille partout, le haut
  des en-têtes produits, et un logo sur chaque carte produit — chacune de ces mesures vue rouge avant son correctif.
- **`brand/sources/`** : l'image source de l'ancien logo, les scripts de tracé et du mot, la démo du lever de soleil,
  les deux essais de métamorphose écartés, les essais de favicon, les images de contrôle (voir son README). Rien n'y
  est servi.

## 4. Ce qui est en cours et pas fini

- **S3, la connexion Google et les comptes** : pas commencé. La forme est convenue (page 03) ; ticket
  `luciformresearch-site/tickets/2026-12-02-s3-la-connexion-google-et-les-comptes.md`.
- **S4, le contact** : pas commencé ; ticket `…/tickets/2026-12-02-s4-le-formulaire-de-contact.md`.
- **S5 (l'agent qui répond) et S6 (la mise en service)** : en attente ; ticket
  `…/tickets/2026-12-02-s5-s6-l-agent-qui-repond-et-la-mise-en-service.md`.
- **Le versement des textes publics dans `site-docs`** (une note par section de page, en deux langues, depuis
  `content/*.ts` du site) : à écrire avec S2 en service ; il relève de S6.
- **Les textes du site** sont des brouillons tirés de la vision, des README et des maquettes : le lot S0 (relecture par
  Lucie) reste à faire ; les pages légales ont des blancs à remplir.

## 5. Reprendre

### Le dépôt du site — tablette, `~/git_workspaces/t0w3r/02-12-2026-site-front`

- Branche `main` (pas de PR dans ce dépôt pour l'instant), dernier commit poussé `f37b43f`, arbre propre.
- Rebâtir et contrôler :
  ```sh
  cd ~/git_workspaces/t0w3r/02-12-2026-site-front
  npm install
  ~/.cache/rag3weaver-build/poste lourd npm run build      # export dans out/, puis le contrôle « rien d'un tiers »
  npm run check:layout                                     # Chromium sans tête de ~/.cache/ms-playwright
  ```
- Servir `out/` en local : `cd out && python3 -m http.server 8765 --bind 127.0.0.1` (c7 le sert sur 127.0.0.1:8765
  pour Lucie). Racine attendue : `/` (liens absolus).
- `NEXT_PUBLIC_API_BASE=http://localhost:7970 npm run dev` pour travailler contre un hôte local.

### S2, l'entrée publique — tablette, `~/git_workspaces/t0w3r/02-12-2026-public-entry` ; luciepc, `~/git_workspaces/t0w3r/02-12-2026-public-entry`

- Branche `public-entry/02-12-2026-search`, dernier commit poussé `c72354a71d`, en file au pousseur.
- Rejouer ses témoins (tablette ; mon target `~/git_workspaces/t0w3r/target`, 5,8 Go) :
  ```sh
  cd ~/git_workspaces/t0w3r/02-12-2026-public-entry/extension/rag3weaver
  export RAG3DB_LIB=$(basename "$(readlink -f ~/.cache/rag3db-libs/courant)")
  . scripts/lib_du_magasin.sh && exporter_la_lib
  CARGO_TARGET_DIR=$HOME/git_workspaces/t0w3r/target ~/.cache/rag3weaver-build/poste lourd \
    cargo test -j 16 --lib --features rag3db-native,daemon,code public_entry
  ```
- Si le pousseur le rend rouge : lire son message dans `~/.cache/rag3weaver-build/pusher/inbox/t0w3r-2.txt` (luciepc),
  corriger sur une branche au nom neuf, rattester `check_features`, redéposer sous le même id.
- Après l'atterrissage : retirer les deux worktrees et le target de la tablette, et
  `~/.cache/rag3weaver-build/target-t0w3r-2` à luciepc.

### S3 — à commencer

Depuis une branche neuve sur `origin/master` après l'atterrissage de S2 (S3 s'appuie sur `public_entry`) ; la forme
est dans la page 03, les témoins attendus dans son ticket.

### Les worktrees de docs — tablette

`~/git_workspaces/t0w3r/02-12-2026-etude` (branche `logos/02-12-2026-rag3weaver`, en file), `…/02-12-2026-etude-phase-0`
et `…/02-12-2026-site-plan` (leurs lots ont atterri) : à retirer une fois le lot des logos passé.

## 6. Les décisions attendues de Lucie

1. **Le favicon** : garder celui du site (le symbole en encre qui s'éclaircit sur un onglet sombre), ou l'une des
   variantes « noir, sauf le soleil » (`brand/sources/favicon/essai-blanc/` : tuile noire, L et R anthracite ou gris,
   soleil blanc ; ma préférence, la variante 3 avec la lueur et le liseré). Les essais dorés sont écartés.
2. **Les textes du site** à relire (S0), et les **prix** affichés ou non (aujourd'hui « contact us »).
3. **L'hébergement** de l'hôte (OVHcloud VPS-1 recommandé, ~4,84 € HT par mois), et **Cloudflare Pages ou Vercel Pro**
   pour le front (Vercel Hobby interdit l'usage commercial).
4. **Tailscale** Personal (non commercial) ou Standard.
5. **Les mentions légales** (structure, SIREN, adresse, directrice de la publication) pour `/legal` et `/privacy`.
6. **Le seuil global par jour** de l'agent qui répond (S5).
7. **Le secret du client OAuth** et la clé de `luciform-mail`, à créer le jour où l'hôte en aura besoin.
8. Pour t0w3r (étude 03) : le **retour automatique sans accord** après une coupure de l'hôte, à la manière de deploy-rs.

## 7. Les tickets ouverts

- `luciformresearch-site/tickets/2026-12-02-s3-la-connexion-google-et-les-comptes.md`
- `luciformresearch-site/tickets/2026-12-02-s4-le-formulaire-de-contact.md`
- `luciformresearch-site/tickets/2026-12-02-s5-s6-l-agent-qui-repond-et-la-mise-en-service.md`
- et, côté archi, `rag3weaver-archi/tickets/2026-12-02-entree-publique-les-trois-bornes.md`, dont dépend S5.

## 8. Les passes lourdes

Aucune passe à moi ne tourne : l'attestation `check_features` de S2 a fini (VERT 8/8) ; aucun processus sur
`target-t0w3r-2` à luciepc, aucun bâti à la tablette.
