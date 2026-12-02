# t0w3r : l'étude de la phase 0 « nous d'abord »

2 décembre 2026, session t0w3r-2, pour t0w3r-main et sa page `02-la-phase-0-nous-d-abord.md` (même dossier). Pendant
la phase 0, t0w3r tient d'abord notre propre infrastructure : à luciepc, l'hôte 7970, l'hôte de démo 7991, les
embeddings, le pousseur et les minuteurs. Le premier fournisseur est systemd --user par SSH ; le cloud et les domaines
viennent ensuite. Le code va sous `src/infra/` de rag3weaver (c7 refuse le nom t0w3r dans rag3weaver).

Cette page complète `00-l-etude.md` et en garde la méthode : des pages officielles lues le 2 décembre 2026, une
source par fait, et deux marques, **(non vérifié)** et **(tiers)**. Le site de Scaleway répond 403 aux lectures
directes : ses faits viennent de ses dépôts GitHub (`scaleway/docs-content`, le fournisseur Terraform, la CLI) ou
d'extraits de recherche. Même règle pour les licences : MIT, Apache-2.0, BSD et ISC sont réutilisables, MPL-2.0 se
prend comme outil externe, GPL, AGPL, BUSL et SSPL sont écartées.

## La réponse courte

- **Tenir des unités systemd par SSH** : aucun outil ne voit un port tenu **hors** de ses unités (l'hôte de démo 7991
  dans un `session-*.scope`). Chacun compare seulement les unités qu'il gère ; le conflit n'apparaît qu'au démarrage,
  quand l'adresse est déjà prise (déduction : aucune documentation n'en parle). Le relevé de P0 (`systemctl show`,
  `ss -ltnpH`, `ps -o uunit`) est déjà une différence.
- **La meilleure forme de plan** est celle de NixOS : la liste des unités qui seraient redémarrées, rechargées,
  démarrées ou arrêtées, mais sans la raison. **Le meilleur retour** est le « magic rollback » de deploy-rs :
  l'outil doit se reconnecter et confirmer après l'activation, sinon tout revient seul. Ansible ne montre que le diff
  du fichier d'unité.
- **Cloudflare Tunnel** se crée et se route entièrement par API, avec un jeton à deux permissions, limité à une zone,
  à des adresses IP et à une date. **Access** contrôle l'identité en bordure, mais ne protège rien si l'origine ne
  vérifie pas son jeton signé. Gratuit jusqu'à 50 utilisateurs.
- **Tailscale** : une règle (`grant`) d'une ligne dit « seul `tag:ci` atteint `tag:gpu` en tcp:8080 ». Des tests
  inscrits dans la politique refusent un changement qui les casse, et les clés éphémères et étiquetées se créent par
  OAuth.
- **Scaleway** : une clé appartient à une application dédiée. Elle est limitée à un projet et à quelques ensembles
  de permissions, à des IP publiques par une condition, et elle a une date d'expiration. On ne peut pas l'écrire en
  refus : une règle ne fait qu'accorder.

## 1. Tenir des unités systemd déclarées, par SSH

**Ansible** (GPL-3.0 : écarté comme dépendance)
- *Déclare* : un playbook. `template` écrit le fichier d'unité, `ansible.builtin.systemd_service` règle son état.
- *Avant d'appliquer* : `--check --diff` montre le diff du contenu pour le seul fichier écrit par `template`. Pour
  l'état d'un service (`diff_support: none`), une simple ligne changed ou ok, sans dire ce qui redémarrera.
  https://docs.ansible.com/ansible/latest/collections/ansible/builtin/systemd_service_module.html
  Une tâche qui dépend du résultat d'une précédente ne montre rien en mode check.
  https://docs.ansible.com/ansible/latest/playbook_guide/playbooks_checkmode.html . Les handlers de redémarrage en
  mode check ne sont pas documentés ; d'après le code, ils sont listés sans être exécutés **(non vérifié)**.
  https://raw.githubusercontent.com/ansible/ansible/devel/lib/ansible/plugins/strategy/__init__.py
- *Unités --user* : `scope: user` demande le bus D-Bus de l'utilisateur, donc `XDG_RUNTIME_DIR=/run/user/<uid>`, et
  ce bus « n'est pas démarré pendant les tâches d'Ansible » (page du module). Le linger, pour que `/run/user/<uid>`
  existe sans session ouverte, n'est pas dit **(déduction)**.
- *Retour* : aucun.

**home-manager** (MIT)
- *Déclare* : `systemd.user.services` dans `home.nix`.
- *Avant d'appliquer* :
  - `home-manager build` construit la génération sans l'activer, mais ne donne pas de diff : il faut le faire soi-même
    avec nvd ou `nix store diff-closures`.
  - `-n` (`--dry-run`) passe `--dry-run` à sd-switch et saute les crochets `onChange`.
  - `systemd.user.startServices = "suggest"` imprime les commandes `systemctl` au lieu de les lancer.
  - Sources : https://raw.githubusercontent.com/nix-community/home-manager/master/home-manager/home-manager et
    https://raw.githubusercontent.com/nix-community/home-manager/master/modules/systemd.nix
  - **Non vérifié** : si la sortie à vide de sd-switch liste chaque unité (démarrer, arrêter, redémarrer) ; sa page
    a répondu 502. sd-switch est sous GPL-3.0. https://lib.rs/crates/sd-switch
- *Garde* : `checkLinkTargets` refuse d'écraser un fichier qu'il ne gère pas, avant toute écriture.
- *Retour* : `home-manager switch --rollback` réactive la génération précédente.
  https://raw.githubusercontent.com/nix-community/home-manager/master/docs/manual/usage/rollbacks.md
- Le linger n'est pas géré.

**NixOS** (MIT)
- *Déclare* : `systemd.services` dans `configuration.nix`.
- *Avant d'appliquer* : `nixos-rebuild dry-activate` dit « would restart / reload / start / stop the following
  units », sans dire pourquoi. https://www.mankier.com/8/nixos-rebuild ; le manque de raison est discuté sur
  https://discourse.nixos.org/t/how-to-determine-why-nixos-rebuild-restarted-systemd-services/10921 . Les unités
  --user : **non vérifié**.
- *Retour* : `nixos-rebuild switch --rollback`, ou démarrer sur une génération précédente.

**deploy-rs** (MPL-2.0, outil externe)
- *Rôle* : déploie un profil Nix ou NixOS par SSH, y compris un profil d'un utilisateur qui n'est pas root.
- *Le « magic rollback »* : après l'activation, l'outil doit se reconnecter et confirmer dans un délai
  (`confirmTimeout`, 30 s par défaut), sinon le profil revient seul. Ça protège contre un changement qui coupe son
  propre accès.
- `autoRollback` réactive le profil précédent si l'activation échoue. https://github.com/serokell/deploy-rs

**Podman Quadlet** (Apache-2.0, réutilisable)
- *Déclare* : des fichiers `.container`, sous `~/.config/containers/systemd/` pour l'utilisateur ; un générateur en
  tire des unités systemd.
- *Avant d'appliquer* : `podman-system-generator --user --dryrun` imprime les unités générées et les erreurs, sans diff
  avec celles qui tournent. Les unités générées ne se `enable` pas : leur `[Install]` agit à la génération.
  https://docs.podman.io/en/latest/markdown/podman-systemd.unit.5.html
- *Retour* : `AutoUpdate=registry`. `podman auto-update --dry-run` marque `pending` chaque unité qui a une image plus
  récente, et `--rollback` (actif par défaut) revient à l'image précédente si le redémarrage échoue. L'échec est lu
  par sd_notify, pas par un contrôle de santé. https://docs.podman.io/en/latest/markdown/podman-auto-update.1.html

pyinfra, mgmt et comin ne sont pas étudiés.

**Ce que le plan de `src/infra/` peut montrer de plus que tous ceux-là :**
- le diff du fichier d'unité (comme Ansible) ;
- la liste démarrer, arrêter, redémarrer ou recharger (comme NixOS), **avec la raison** de chacune (la ligne qui a
  changé) ;
- les ports libérés et pris, avec le conflit signalé si un processus hors unité tient déjà le port ;
- le linger requis et son état ;
- le point de retour gardé.

Côté retour, la confirmation après coup de deploy-rs vaut d'être reprise : un hôte qui ne répond plus dans le délai
après un changement revient seul à l'état d'avant. Ce retour automatique sans accord reste une question pour Lucie
(voir `01-le-plan.md`).

## 2. Cloudflare Tunnel et Access

**Déclarer un tunnel.** Deux façons :
- géré à distance : configuration chez Cloudflare, `cloudflared` lancé avec un jeton ;
- géré localement : `config.yml` et ses règles d'entrée sur le disque.

Cloudflare recommande la gestion à distance « dans la plupart des cas » et garde la locale pour le développement et
l'existant. https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/do-more-with-tunnels/local-management/

**Des sous-domaines à la volée, tout par API**
(https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/get-started/create-remote-tunnel-api/) :
1. `POST /accounts/{compte}/cfd_tunnel` avec `config_src: "cloudflare"` : rend l'identifiant et le jeton du tunnel ;
2. `PUT /accounts/{compte}/cfd_tunnel/{id}/configurations` : les règles nom d'hôte → service, terminées par une
   règle par défaut (`http_status:404`) ;
3. `POST /zones/{zone}/dns_records` : un CNAME vers `<id>.cfargotunnel.com`, `proxied: true`.

Le jeton d'API n'a besoin que de deux permissions : Account › Cloudflare Tunnel Edit et Zone › DNS Edit. Il se
limite à des zones précises, à des adresses IP clientes et à une date d'expiration.
https://developers.cloudflare.com/fundamentals/api/get-started/create-token/

**systemd** : `cloudflared service install` pose un service **système** (`/etc/systemd/system/cloudflared.service`).
https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/do-more-with-tunnels/local-management/as-a-service/
Une unité --user écrite à la main (`cloudflared tunnel run --token …`) n'est pas documentée **(non vérifié)**.

**Limites**
- Par compte : 1 000 tunnels et 50 000 routes ; par tunnel : 25 répliques et 1 Mo de configuration.
  https://developers.cloudflare.com/cloudflare-one/account-limits/
- Tunnel fait partie de Zero Trust gratuit (« Application Connector »), sans qu'une page le dise gratuit en toutes
  lettres. https://www.cloudflare.com/plans/sase-zero-trust.md
- Envoi limité à 100 Mo par requête en Free et en Pro (Business : 100 ou 200 Mo selon la page ; Enterprise
  configurable jusqu'à 5 Go). https://developers.cloudflare.com/workers/platform/limits/
- Les WebSocket passent. https://developers.cloudflare.com/cloudflare-one/faq/tunnel/
- **Le SSE est mis en tampon** si l'origine n'envoie pas `Content-Type: text/event-stream`. À vérifier sur nos flux
  `/ide/…`. https://developers.cloudflare.com/cloudflare-one/troubleshooting/tunnel/
- Un flux inactif est coupé vers 100 s, il faut des battements **(tiers)**.
- Les conditions des offres Free à Business réservent la vidéo et une part « disproportionnée » de gros fichiers aux
  produits payants ; la section citée vise le CDN et ne nomme pas Tunnel.
  https://www.cloudflare.com/service-specific-terms-application-services/

**Access : ce qu'il garantit**
- L'identité est contrôlée en bordure de Cloudflare. L'origine reçoit `Cf-Access-Jwt-Assertion` et **doit** le
  vérifier : signature RS256 contre les clés de `https://<équipe>.cloudflareaccess.com/cdn-cgi/access/certs`
  (tournées environ toutes les six semaines), plus `aud`, `iss` et `exp`. Sans cette vérification, qui atteint
  l'origine par un autre chemin entre sans contrôle.
  https://developers.cloudflare.com/cloudflare-one/access-controls/applications/http-apps/authorization-cookie/validating-json/
  Avec un tunnel, l'origine n'écoute que sur localhost. La vérification reste une défense en profondeur, à faire dans
  l'hôte.
- Les politiques : Allow, Block, Bypass, Service Auth. Elles choisissent par adresse, domaine de messagerie, groupe
  du fournisseur d'identité, revendication SAML ou OIDC, jeton de service, plage d'IP, pays ou état de l'appareil.
  https://developers.cloudflare.com/cloudflare-one/access-controls/policies/
- Les machines passent par des **jetons de service** (en-têtes `CF-Access-Client-Id` et `CF-Access-Client-Secret`,
  politique Service Auth, durée au choix, 50 par compte). C'est la voie de la CI et des agents.
  https://developers.cloudflare.com/cloudflare-one/access-controls/service-credentials/service-tokens/
- Les sessions durent de « immédiate » à un mois, 24 h par défaut.
  https://developers.cloudflare.com/cloudflare-one/access-controls/access-settings/session-management/
- *Prix* : gratuit jusqu'à 50 utilisateurs, puis 7 $ par utilisateur et par mois.
  https://www.cloudflare.com/plans/sase-zero-trust.md
- **Non vérifié** : qu'Access couvre officiellement WebSocket et SSE. Un rapport de forum montre un passage à
  WebSocket bloqué par l'ordre des règles.

*Agents* : l'API REST, sous le jeton à deux permissions ci-dessus.

## 3. Tailscale

**La politique** est un fichier HuJSON. Les **grants** remplacent les ACL, et `tagOwners` dit qui peut poser
quelle étiquette. https://tailscale.com/kb/1337/policy-syntax
- « Seul `tag:ci` atteint `tag:gpu` sur le port 8080 » s'écrit
  `{"grants":[{"src":["tag:ci"],"dst":["tag:gpu"],"ip":["tcp:8080"]}]}`, sans autre règle qui ouvre.
- Écrire `tcp:8080` : un port nu ouvre aussi UDP et ICMP. https://tailscale.com/docs/reference/syntax/grants
- Pour nous : les embeddings de luciepc derrière `tag:gpu`, et seuls les hôtes qui en ont besoin en source.

**Tests et validation**
- Les sections `tests` et `sshTests` de la politique sont des assertions : un changement qui en casse une est refusé.
  https://tailscale.com/kb/1337/policy-syntax . C'est notre « témoin » de la politique réseau, à déclarer avec elle.
- `tailscale/gitops-acl-action@v1` teste sur la PR et applique à la fusion, sous un client OAuth (portée
  `policy_file`). https://tailscale.com/kb/1306/gitops-acls-github
- Les routes `acl/validate` et `acl/preview` ne figurent que dans une ancienne copie de la doc d'API **(non vérifié
  dans la référence actuelle)**. https://github.com/gbraad/tailscale/blob/main/api.md

**Les clés**
- Une seule fois ou réutilisables, **éphémères** (l'appareil disparaît une fois hors ligne), pré-approuvées,
  étiquetées. Elles expirent en 1 à 90 jours. https://tailscale.com/kb/1085/auth-keys
- Les clients OAuth ont des portées. Avec `auth_keys`, chaque clé créée **doit** porter des étiquettes. Le client
  n'expire pas, ses jetons d'accès durent une heure. https://tailscale.com/kb/1215/oauth-clients
- Pour la CI : un client OAuth qui émet des clés éphémères `tag:ci`.

**Tailscale SSH** : des règles `accept` ou `check`. `check` redemande l'identité, toutes les 12 h par défaut ; la
révocation coupe les sessions ouvertes. https://tailscale.com/kb/1193/tailscale-ssh

**Prix** (https://tailscale.com/pricing)

| Offre | Prix | Ce qu'elle donne |
|---|---|---|
| Personal | gratuit, **non commercial** | 6 utilisateurs, appareils illimités, 50 ressources étiquetées |
| Standard | 8 $ par utilisateur et par mois | |
| Premium | 18 $ par utilisateur et par mois | accès juste à temps, journaux de flux |
| Enterprise | sur devis | |

Une fois t0w3r vendu, Personal ne convient plus : à vérifier avant tout usage commercial.

**Licences** : le client est sous BSD-3-Clause, réutilisable. https://github.com/tailscale/tailscale . Le serveur de
coordination est fermé. Headscale (BSD-3-Clause) le remplace en auto-hébergé, pour un seul tailnet, porté par la
communauté. https://github.com/juanfont/headscale

**Agents** : l'API REST sous client OAuth. Pas de serveur MCP général officiel ; les connecteurs d'Aperture sont en
alpha (https://tailscale.com/docs/aperture/connectors/built-in-connectors), et il existe des MCP communautaires (MIT).

## 4. Une clé Scaleway limitée à un projet

- **Qui porte la clé.** Une clé appartient à un utilisateur ou à une **application** IAM. Elle n'a pas de droits à
  elle : elle hérite de tous ceux de son porteur, dans une seule organisation. D'où une application dédiée qui ne
  porte que cette clé. https://www.scaleway.com/en/docs/iam/how-to/create-api-keys/ (extrait)
- **Politique et règles.** Une politique s'attache à un porteur. Chaque règle associe des **ensembles de
  permissions** (par exemple ContainersFullAccess) à une **portée** : l'organisation, ou une liste de projets.
  « Un projet et trois ensembles », c'est possible.
  https://raw.githubusercontent.com/scaleway/docs-content/main/pages/iam/policies-permissions/policy.mdx
- **On ne peut pas refuser.** Les règles ne font qu'accorder, selon la doc. La CLI montre pourtant un argument
  `rules.{index}.deny`, en contradiction avec la doc **(non vérifié : récent ou en préversion ?)**.
  https://raw.githubusercontent.com/scaleway/scaleway-cli/master/docs/commands/iam.md
- **Conditions** (en CEL) :
  - sur la requête : `request.ip` avec `inIpRange(ip, sous-réseau)`, adresses publiques seulement ; aussi
    `request.time` et `request.user_agent` ;
  - sur la ressource : `resource.name`, par exemple `startsWith("/t0w3r/")` dans Secret Manager, pour une partie
    des produits seulement (la liste n'a pas pu être lue) ;
  - plusieurs politiques se cumulent : une seule qui correspond suffit.
  - https://raw.githubusercontent.com/scaleway/docs-content/main/pages/iam/policies-permissions/understanding-policy-conditions.mdx
- **Expiration** : `expires_at` sur la clé ; dans Terraform, la changer recrée la clé. `default_project_id` ne vaut
  que pour l'Object Storage. https://raw.githubusercontent.com/scaleway/terraform-provider-scaleway/master/docs/resources/iam_api_key.md
- **Création** :
  - par Terraform : `scaleway_iam_application`, puis `scaleway_iam_policy` (une règle avec `project_ids`,
    `permission_set_names` et `condition`), puis `scaleway_iam_api_key` (`expires_at`) ;
  - par la CLI : `scw iam application create`, `scw iam policy create`, `scw iam api-key create`.
  - Le secret n'est montré qu'une fois : il va directement au coffre, jamais dans une conversation.
    https://raw.githubusercontent.com/scaleway/terraform-provider-scaleway/master/docs/resources/iam_policy.md
- **Audit Trail**
  - Couvre IAM, Serverless Containers et Secret Manager ; **pas encore** Container Registry ni Domaines et DNS.
    https://raw.githubusercontent.com/scaleway/docs-content/main/pages/audit-trail/reference-content/resource-integration-with-adt.mdx
  - Des alertes toutes faites sur la création et la suppression des clés. Les événements sont gardés 90 jours, au-delà
    il faut les exporter **(extraits)**.
  - **Non vérifié** : si les actions faites par une clé sont journalisées clé par clé.

## Ce que la phase 0 en tire

1. **Le relevé avant tout** : ports, unités, scopes et linger. Aucun outil ne voit ce qui tourne hors de ses unités,
   et c'est notre cas réel (l'hôte de démo 7991).
2. **Un plan d'unités à quatre étages** : le diff du fichier, l'action par unité et sa raison, les ports, le point de
   retour. On y reprend le `dry-activate` de NixOS et le `--diff` d'Ansible, en mieux.
3. **Une confirmation après coup**, à la deploy-rs : un changement qui coupe l'accès à l'hôte revient seul. Le
   retour sans accord reste à trancher par Lucie.
4. **Pour les domaines** : un tunnel géré à distance, des noms d'hôte créés par API sous un jeton à deux permissions,
   limité à la zone et à nos IP. Access devant tout ce qui n'est pas public, avec le jeton signé vérifié dans l'hôte
   et des jetons de service pour la CI. Le type de contenu des flux SSE est à vérifier.
5. **Pour le réseau** : les embeddings derrière une étiquette Tailscale, et une règle d'une ligne avec ses tests
   déclarés dans la politique. Des clés éphémères étiquetées pour la CI. La politique se versionne comme une
   déclaration de t0w3r, testée avant d'être appliquée.
6. **Pour Scaleway** : une application par usage, une clé limitée à un projet, aux ensembles nécessaires et à nos IP,
   avec une date d'expiration. Son secret n'est jamais vu par un agent.

## Ce qui reste à vérifier

- La sortie à vide de sd-switch : liste-t-elle les unités une à une ?
- `nixos-rebuild dry-activate` sur des unités --user.
- Une unité --user pour `cloudflared`, et le passage du SSE et des WebSocket derrière Access.
- Les routes `acl/validate` et `acl/preview` de Tailscale dans la référence actuelle.
- Le `deny` de la CLI Scaleway, et la liste des produits qui acceptent des conditions sur les ressources.
- La journalisation par clé dans l'Audit Trail de Scaleway.
