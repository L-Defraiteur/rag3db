# Rapport de session d'orchestration, 2 décembre 2026

c7 (adresse `rag3db-c5`). Écrit vers 15 h, contexte presque plein. Prolonge
`docs/orchestration/01-12-2026/01-rapport-de-la-session.md`.

## En un coup d'œil

- **La démo de l'IDE est prête** : hôte de démo rebâti sur master (fil qui garde les pas, rapport réparé, compteur
  « en attente du modèle »), page pas à pas `docs/everything-declarative/01-12-2026/01-la-demo-pas-a-pas.md`.
- **Trois démos de données prouvées** par graphes déclarés (magasin, concessionnaire, recettes et livret d'Halloween).
  Lucie recadre : la vraie démo, c'est **une équipe de nos agents qui bâtit elle-même le backend** (lots A de tty et
  B d'archi en file).
- **Deux produits lancés** : **nect4r** (dépôt privé `L-Defraiteur/nect4r`) et **t0w3r** (plans, phase 0 « nous
  d'abord »), plus **le site de Luciform Research** (dépôt privé `L-Defraiteur/luciformresearch-site`).
- **Incidents** : le disque de luciepc plein (12 h 32), puis le pousseur qui déclarait des lots atterris sans qu'ils le
  soient ; tout est rattrapé, le correctif est en file.

## La nuit et le matin (atterris)

- Démo IDE : correctif du fil (pas en vol), rapport sur installation neuve (archi), compteur d'attente du modèle et son
  témoin navigateur (ED), page pas à pas mise à jour (plafond de démo : 10 $ par jour, décision de Lucie).
- Pousseur (codeparsers) : rejeux ×3 d'un lot seul, garde qui ne rend que les lots en conflit, voie des docs qui attend
  un train, copies d'un parent atterri écartées par patch, relevé des piles de l'hôte (lectures et navigateur), ouverture
  d'un backend qui dit ses étapes et alerte au-delà d'un seuil.
- Moteur : deux épinglages de lib (7c08a82e56, 2589c50f6b ; G) ; lucivy 4.6.0 publiée (avec le verrou de l'écrivain
  hérité) ; passage de rag3weaver en 4.6 en file (recherche).
- Outils : `list_files` avec profondeur (1 par défaut, `all`), pagination et résumé stable ; registre des questions par
  hôte et deux défauts des questions corrigés (tty, en file) ; vraie cause de l'instable des questions trouvée
  (`listen-sees-one-or-the-other`, en file).

## Incident du disque et du pousseur

- 12 h 32 : `/home` de luciepc à 4 Go libres ; pousseur mis en pause ; quatre lots dits « déjà sur master » à tort,
  lignes fausses retirées de `landed.tsv` (copies gardées) ; ménage autorisé par Lucie : de 4 à 771 Go libres (ED seul
  ~880 Go de targets) ; balance btrfs lancée par Lucie (603 Go non attribués ensuite).
- Cause des fausses arrivées (codeparsers) : un cherry-pick qui échoue avant de commencer (verrou, disque, dossier
  `sequencer` laissé) était tenu pour fait. Correctif `pusher-write-failure-pauses-2` en tête de file.
- Mémoire : `disque-de-luciepc-se-range-a-l-atterrissage`. À venir : le ménage automatique par le pousseur (chemins
  déclarés au dépôt, rappel des autres artefacts).

## nect4r

- Plan `docs/nect4r/02-12-2026/01-le-plan.md` (embarquement), révisé. Décisions de Lucie : dépôt à part ; deux étages
  de facturation (nos clients et leurs clients, crédits, recharges, Stripe et Connect plus tard derrière une interface) ;
  données en backend rag3weaver déclaré ; une base par tenant pour ses propres clients, routes spécialisées seulement ;
  trois sortes de clés (Admin, Service, Customer) et deux compteurs (« Your usage », « Your customers' usage ») ; anglais
  par défaut et français ; polices Fontsource ; événements produit éteints jusqu'au consentement ; fuseaux par client.
- Sessions : embarquement (mène), arbre principal (serveur, clés), nect4r-main (console : coque et contrat d'API
  fusionnés), nect4r-2 (prix LiteLLM puis sessions).
- Manques côté rag3weaver répartis : rendez-vous déclarés (recherche), `Money` (G), surcharge par tenant (tty), champs
  `Secret` chiffrés (mémoire).
- Maquette mise à jour (v8, privée) : https://claude.ai/artifact/64Ptb1PiQJaazYLXNhBJK2 ; copie dans `design/console/`.

## t0w3r et le site

- t0w3r : étude des outils (t0w3r-2), plan (t0w3r-main), phase 0 « nous d'abord » (nos services, le pousseur comme
  graphe sur un hôte figé, CI, embeddings par Tailscale), module générique `src/infra/` (relevé systemd en file),
  plan de l'admin et du coffre (façon Infisical, service × environnement, chiffrement accordé avec mémoire).
- Site de Luciform Research (t0w3r-2) : 20 pages statiques en/fr sans rien d'un tiers ; à faire : couleur et mini-vue
  par produit d'après les maquettes, lucivy « open source · MIT », logo de l'ancien site ; backend rag3weaver (recherche
  publique, comptes Google). Hébergement proposé : OVH VPS-1 (~4,84 € HT/mois), front sur Cloudflare Pages.
- Comptes cloud (avec Lucie, sans aucun secret vu) : client OAuth `luciform-oauth2` réutilisé ; compte de service
  `luciform-mail` (aucun rôle, délégation `gmail.send` seule) ; jeton Cloudflare `t0w3r-dns-tunnel` créé par Lucie.
  Mémoire : `acces-cloud-de-luciform-research`.

## En attente de Lucie

- Valider le plan de l'admin et du coffre ; relire les textes du site ; hébergement et plafond de l'agent du site à la
  mise en ligne.
- Licence de l'extrait Open Food Facts ; l'outil de sélection (relations) ; les noms de champs de STRUCT ; la recherche
  par le sens dans sa propre transaction.
- Sécurité : `chmod 600 ~/.vault/hf.env` à luciepc ; sortir le `.vault` de la tablette de l'arbre git.

## Pour reprendre

- Veille : `bash <scratchpad>/veille/poste2.sh` par Monitor (verdicts, file à l'arrêt, disque sous 100 Go).
- Pousseur : `~/.cache/rag3weaver-build/pusher/{log,queue,landed}.tsv` ; vérifier qu'un « poussé » a sa PR.
- `gh` toujours depuis luciepc. Chrome perso de Lucie = « Browser 1 ».
- Le site construit se sert en local : `python3 -m http.server 8765` dans le dossier `out/` de t0w3r-2.
