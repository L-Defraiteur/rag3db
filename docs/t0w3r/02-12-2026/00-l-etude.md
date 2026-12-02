# t0w3r : l'étude des outils établis

2 décembre 2026, session t0w3r-2, à la demande de c7 et pour le plan de t0w3r-main
(`01-le-plan.md`, même dossier). t0w3r, c'est rag3weaver qui tient l'infrastructure déclarée d'un client, « simple
comme Qovery, polyvalent comme Scaleway » (vision : `extension/rag3weaver/visions/2026-11-30-les-couches-de-produits-et-les-formules.md`,
section « Notre redis à nous » et suivantes ; graine `t0w3r` dans `graines.csv`).

**Méthode.** Seize outils, lus le 2 décembre 2026 sur leurs pages officielles (documentation, prix, licence, dépôt).
Chaque fait porte sa source. Ce qui n'a pu être vérifié sur une page officielle est marqué **(non vérifié)**, et ce qui
vient d'un forum, d'un avis ou de la presse est marqué **(tiers)**. Le site de Scaleway a répondu 403 aux lectures
directes : ses faits viennent d'extraits de ses pages donnés par la recherche, ou de ses dépôts GitHub.

**Licences.** Pour t0w3r, seules MIT, Apache-2.0, BSD et ISC sont réutilisables. MPL-2.0 (copyleft par fichier) se
prend comme outil externe, jamais en code copié. GPL, AGPL, BUSL et SSPL sont **écartées**, et c'est dit pour chacune.

## La réponse courte

- **La cible de la démo v1 : Docker sur une machine du client, par SSH, à la Kamal.** Il ne faut que SSH, Docker et
  les ports 80 et 443, plus un registre, qui peut être local. Aucun compte cloud à brancher. Kamal (MIT) sert de
  référence, pas de dépendance. En entrée, un Dockerfile ; un compose plus tard, comme Coolify. Arrêté avec t0w3r-main
  le 2 décembre.
- **Personne ne montre un vrai plan pour un déploiement d'application.** Kamal, Coolify, Fly.io, Dokku et CapRover ne
  montrent rien avant d'appliquer. Seuls les outils d'infrastructure (Terraform, OpenTofu, Pulumi, Nomad) et deux
  plateformes (Qovery, par Terraform, et Railway, par son IaC de 2026) produisent un diff.
- **Le retour en arrière des autres ne couvre que l'image, et jamais les données.** Railway et Render reprennent aussi
  les variables ; tous les autres, l'image seule, ou c'est non documenté. Aucun ne revient sur les volumes ni sur les
  bases. Seul Nomad a un vrai `revert`, avec un retour automatique si le déploiement échoue.
- **Notre écart** : un plan joué à vide qui dit tout. Ce qui change, avec le digest de l'image ancien → neuf, les
  ports, les routes et les variables par nom, les secrets en références. Ce qui ne bouge **pas** (volumes, bases). Le
  point de retour gardé. Ensuite, un retour image + configuration + version des secrets ensemble, les données exclues
  et dites. Le tout signé de la tâche d'agent qui l'a proposé.

## Outil par outil

### Les plateformes (PaaS)

**Qovery**
- *Déclare* : Terraform ou OpenTofu, par le fournisseur `qovery/qovery` (grappes, projets, environnements, services,
  bases, variables, déploiements). Un exporteur traduit un environnement existant en HCL.
  https://www.qovery.com/docs/terraform-provider/overview
- *Plan* : `terraform plan`. Un changement fait dans la console devient une dérive, que le prochain apply efface. Les
  secrets n'apparaissent jamais comme dérive, puisque l'API ne les rend pas (même page).
- *Retour* : on redéploie une version, un commit ou un tag d'image tiré de l'historique.
  https://www.qovery.com/docs/configuration/organization/policy-examples/roll-back-bad-release.md
  La restauration des variables n'est pas documentée. Les bases sont à part : une restauration à un instant donné
  sur RDS crée une nouvelle instance.
  https://www.qovery.com/docs/getting-started/guides/advanced-tutorials/restoring-rds-point-in-time.md
- *Aperçus* : `auto_preview`, à partir d'un environnement modèle, ouvert à l'ouverture d'une PR et retiré à la fusion.
  Les services, les bases, les variables et les secrets sont clonés, mais pas les données, qu'un job de démarrage
  amorce. https://www.qovery.com/docs/getting-started/guides/use-cases/preview-environments
- *Secrets* : chiffrés, en écriture seule par l'API. Portée projet, environnement ou service, la plus étroite gagne.
  Injectés en variables ou en fichier. Magasins externes : AWS Secrets Manager et Parameter Store, GCP Secret Manager.
  https://www.qovery.com/docs/configuration/environment-variables
- *Prix* : gratuit (3 utilisateurs, une grappe), puis 299, 899 et 2 999 $ par mois, plus 0,16 $ la minute de
  déploiement au-delà du forfait. Les agents IA ne comptent pas comme utilisateurs. https://www.qovery.com/pricing
- *Licence* : plan de contrôle propriétaire. Le moteur serait sous GPL-3.0 **(non vérifié : métadonnées d'agrégateur)**,
  donc écarté. https://github.com/Qovery/engine
- *Agents* : API REST, CLI, Terraform. Un serveur MCP officiel (`mcp.qovery.com/mcp`), en lecture seule par défaut,
  et une compétence pour Claude Code. https://www.qovery.com/docs/copilot/mcp-server ,
  https://www.qovery.com/docs/getting-started/quickstart/ai-agent
- *Faiblesse* : cher pour une petite équipe **(tiers)**. https://g2.com/products/qovery-qovery/reviews

**Coolify**
- *Déclare* : pas de fichier à lui. Un docker-compose, avec des variables « magiques » (`SERVICE_FQDN_*`,
  `SERVICE_PASSWORD_*`, `${VAR:?}` pour une valeur requise) ; tout le reste se règle dans l'interface ou l'API.
  https://coolify.io/docs/knowledge-base/docker/compose
- *Plan* : aucun trouvé.
- *Retour* : on choisit une image précédente parmi celles gardées sur le serveur (taguées par commit ou par PR). La
  restauration des variables n'est pas documentée ; un guide tiers dit qu'elles ne reviennent pas.
  https://coolify.io/docs/applications/deployments/rollbacks . Bases : sauvegardes planifiées vers S3, restauration à
  part. https://coolify.io/docs/databases/backups
- *Aperçus* : un interrupteur par application, déclenché par l'application GitHub. Un compose est copié en entier par
  PR, donc chaque aperçu a sa base neuve et vide. https://coolify.io/docs/applications/deployments/preview-deployments
- *Secrets* : par application, plus des variables partagées (équipe, projet, environnement, serveur). Une valeur
  « verrouillée » n'est plus jamais montrée. Magasins externes : Doppler, Infisical, Vault. Le chiffrement au repos
  n'est pas dit. https://coolify.io/docs/applications/configuration/environment-variables
- *Prix* : auto-hébergé gratuit ; en nuage, 5 $ par mois pour 2 serveurs, puis 3 $ par serveur. https://coolify.io/pricing/
- *Licence* : Apache-2.0, toutes les fonctions comprises, **réutilisable**. https://coolify.io/philosophy
- *Agents* : API REST `/api/v1`, CLI, et un MCP intégré sur `/mcp`, sous jeton. https://coolify.io/docs/integrations/mcp
- *Faiblesse* : onze failles critiques publiées en janvier 2026, dont des contournements d'authentification et des
  exécutions de code à distance **(presse)**. https://thehackernews.com/2026/01/coolify-discloses-11-critical-flaws.html

**Railway**
- *Déclare* : `railway.json` et `railway.toml` sont dépréciés (date de fin donnée comme le 1er décembre 2026 ou le
  1er janvier 2027 selon la page). Ils sont remplacés par une IaC en TypeScript, `.railway/railway.ts` (Python et Go
  en bêta) : services, bases, volumes, domaines, variables, répliques. https://docs.railway.com/infrastructure-as-code
- *Plan* : `railway config plan` (`--json`, `--detailed-exit-code`) puis `apply --plan <fichier>`, valeurs masquées
  par défaut (même page). Dans l'interface, un diff des « changements en attente ». https://docs.railway.com/guides/staged-changes
- *Retour* : l'image **et les variables** du déploiement choisi, sans reconstruction, dans la limite de la rétention
  (24 h en gratuit, 72 h en Hobby). Les volumes ne reviennent pas. https://docs.railway.com/guides/roll-back-bad-deploy
  Une autre page dit que le retour reprend la source **(contradiction dans leurs docs)**. https://docs.railway.com/reference/deployments
- *Aperçus* : environnements de PR, réglés par projet ; bases vides par défaut, une copie des volumes en bêta
  **(tiers : forum)**. https://station.railway.com/questions/databases-and-pr-environment-f6d4a5c8
- *Secrets* : variables par service et partagées par environnement, avec des références (`${{shared.KEY}}`). Une
  variable « scellée » n'est jamais montrée et reste hors des aperçus. Synchronisation depuis Doppler.
  https://docs.railway.com/guides/variables
- *Prix* : à l'usage, pas par siège : environ 20 $ par vCPU-mois et 10 $ par Go de RAM-mois. Forfaits à 0, 5 et
  20 $. https://railway.com/pricing
- *Licence* : plateforme propriétaire.
- *Agents* : API GraphQL publique, et un MCP officiel, hébergé ou local (`railway mcp`), qui laisse de côté les outils
  destructeurs. https://docs.railway.com/ai/mcp-server
- *Faiblesse* : des pannes répétées en 2026. https://blog.railway.com/p/incident-report-july-2-2026-us-east-services-outage

**Render**
- *Déclare* : `render.yaml` (Blueprint) à la racine du dépôt, validable par `render blueprints validate`.
  https://render.com/docs/blueprint-spec
- *Plan* : la liste des changements à la première mise en place, et `render ea blueprints plan` puis `approve` (en
  accès anticipé). Aucun aperçu documenté pour les synchronisations suivantes, qui sont automatiques par défaut.
  Retirer une ressource du fichier ne la supprime pas. https://render.com/docs/infrastructure-as-code
- *Retour* : l'artefact ou l'image, la commande de démarrage, le nombre d'instances et **les variables**. Pas les
  disques, ni le plan de calcul, ni les domaines. Un retour fait depuis l'interface coupe le déploiement automatique.
  https://render.com/docs/rollbacks
- *Aperçus* : une copie par PR (`previews.generation`, à partir du plan Pro), bases et disques vides amorcés par
  `initialDeployHook`, facturés à la seconde. https://render.com/docs/preview-environments
- *Secrets* : variables, fichiers secrets sous `/etc/secrets/`, groupes d'environnement. Une variable en `sync: false`
  n'est demandée qu'une fois et reste hors des aperçus. https://render.com/docs/configure-environment-variables
- *Prix* : forfaits par espace de travail (0, 25 et 499 $ par mois), plus le calcul à la seconde.
  https://render.com/pricing
- *Licence* : SaaS fermé **(non vérifié : pas de page de licence)**.
- *Agents* : MCP hébergé (`mcp.render.com/mcp`). Il crée des services, règle des variables, lance des déploiements,
  lit les journaux et fait du SQL en lecture seule ; il ne supprime rien et ne change pas l'échelle.
  https://render.com/docs/mcp-server . Aussi une API REST, une CLI et un fournisseur Terraform.
- *Faiblesse* : un retour ne touche jamais aux données (même page que le retour).

**Fly.io**
- *Déclare* : un `fly.toml` par application : services, `[env]`, taille de machine, volumes, processus, stratégie de
  déploiement (progressif, immédiat, canari, bleu-vert) et `release_command`. Aucune déclaration d'ensemble ni de base.
  https://docs.fly.io/reference/configuration
- *Plan* : aucun trouvé.
- *Retour* : on redéploie une image précédente (`fly deploy --image`). Seule l'image revient ; les secrets et
  `fly.toml` restent **(tiers : réponse de la communauté)**. Les images ne sont pas gardées indéfiniment.
  https://www.fly.io/docs/blueprints/rollback-guide/
- *Aperçus* : une action GitHub (`fly-pr-review-apps`), une application par PR ; rien pour les données.
  https://docs.fly.io/blueprints/review-apps-guide
- *Secrets* : un coffre par application. L'API sait chiffrer mais pas déchiffrer, et `list` ne montre que des
  empreintes. Mise en attente par `--stage`. https://docs.fly.io/apps/secrets
- *Prix* : à l'usage, par organisation ; 5 $ par mois offerts sur le plan gratuit. https://docs.fly.io/about/pricing
- *Licence* : plateforme propriétaire. Le fournisseur Terraform est archivé depuis le 1er mars 2024.
  https://github.com/fly-apps/terraform-provider-fly
- *Agents* : API Machines, GraphQL, flyctl, et un serveur MCP expérimental (`fly mcp server`).
  https://fly.io/docs/flyctl/mcp-server/
- *Faiblesse* : des incidents fréquents, dont 15 h de panne du plan de contrôle en janvier 2026 **(tiers)**.
  https://isdown.app/status/fly-io/outage-history

### Les outils auto-hébergés

**Kamal** (37signals)
- *Déclare* : `config/deploy.yml`, plus `config/deploy.<destination>.yml` fusionné avec `-d`. On y met le service,
  l'image, les serveurs par rôle, le registre, l'env, le proxy et les « accessoires » (les bases). Une clé inconnue
  est une erreur. https://kamal-deploy.org/docs/configuration/overview/
- *Plan* : **aucun**. Pas de dry-run, de plan ni de diff dans la liste des commandes.
  https://kamal-deploy.org/docs/commands/view-all-commands/ . `kamal config` imprime la configuration fusionnée,
  secrets compris, sans rien dire de ce qui va changer. https://kamal-deploy.org/docs/commands/config/
- *Retour* : `kamal rollback <version>` relance un conteneur d'une image encore présente sur l'hôte, sans rien tirer
  du registre. L'élagage au déploiement peut l'avoir retirée. https://kamal-deploy.org/docs/commands/rollback/
  La restauration de l'env n'est pas documentée, et rien n'est dit des accessoires ni des volumes.
- *Aperçus* : aucun. Seulement des destinations statiques, un fichier par environnement.
- *Ce que la machine cible demande* : SSH avec la clé de l'opérateur (root par défaut), Docker (`kamal setup`
  l'installe par get.docker.com), les ports 80 et 443 libres pour kamal-proxy, l'accès au registre, et un équilibreur
  devant s'il y a plusieurs serveurs. https://kamal-deploy.org/docs/installation/ ,
  https://kamal-deploy.org/docs/commands/setup/ . Le registre peut être local (`server: localhost:<port>`).
  https://kamal-deploy.org/docs/configuration/docker-registry/
- *Secrets* : `env.clear` et `env.secret` ; les valeurs se lisent dans `.kamal/secrets*` (format dotenv, avec
  substitution `$(...)`) et arrivent dans le conteneur par un fichier d'env posé sur l'hôte.
  https://kamal-deploy.org/docs/configuration/environment-variables/ . `kamal secrets fetch` sait lire 1Password,
  Bitwarden, AWS, GCP, Doppler, Passbolt et LastPass. https://kamal-deploy.org/docs/commands/secrets/
- *Prix* : gratuit. *Licence* : MIT, **réutilisable**. https://github.com/basecamp/kamal
- *Agents* : la CLI seule ; pas d'API et pas de MCP officiel trouvé.
- *Faiblesse* : ni montée en charge automatique ni répartition de charge entre serveurs **(tiers)**.
  https://judoscale.com/blog/kamal-vs-paas

**Dokku**
- *Déclare* : un Dockerfile, des buildpacks ou un Procfile, plus `app.json` : scripts avant et après déploiement,
  contrôles de santé, nombre de processus, cron. Le reste se fait par des commandes `dokku …`.
  https://dokku.com/docs/appendices/file-formats/app-json/
- *Plan* : aucun.
- *Retour* : pas de commande. On passe par `git:sync <ref> --build` ou `git:from-image` avec une image précédente.
  https://dokku.com/docs/deployment/methods/git/ . La configuration vit à part des versions, donc elle ne revient pas
  (déduction).
- *Aperçus* : des « review apps » par l'action GitHub officielle (`apps:clone`). https://github.com/dokku/github-action
- *Secrets* : `dokku config:set`, rangé dans `/var/lib/dokku/config/<app>`, chiffrement non dit. Portée globale,
  puis groupe, puis application. https://dokku.com/docs/configuration/environment-variables/
- *Prix* : gratuit ; Dokku Pro (interface web et API JSON) coûte 849 $ une fois. https://pro.dokku.com/
- *Licence* : MIT, **réutilisable**. https://github.com/dokku/dokku
- *Agents* : la CLI par SSH, et un MCP communautaire. https://mcpservers.org/de/servers/alex-galey/dokku-mcp
- *Faiblesse* : une seule machine, sauf à passer par l'ordonnanceur k3s. https://dokku.com/docs/deployment/schedulers/k3s/

**CapRover**
- *Déclare* : `captain-definition` (une source de construction) ; l'env, les ports et les volumes se règlent dans le
  tableau de bord. https://caprover.com/docs/deployments/captain-definition
- *Plan* : aucun. https://caprover.com/docs/reference/cli
- *Retour* : en un clic sur l'une des 50 dernières versions, **image seule** : la page dit en clair que les variables
  ne reviennent pas. https://caprover.com/docs/applications . Un ticket signale un retour revenu à la version
  courante avec un registre auto-hébergé. https://github.com/caprover/caprover/issues/1704
- *Aperçus* : aucun. *Secrets* : variables d'application en clair ; la documentation prévient qu'elles peuvent finir
  dans les sauvegardes, et les ARG de construction dans l'image.
- *Prix* : gratuit. *Licence* : Apache-2.0, **réutilisable**. https://raw.githubusercontent.com/caprover/caprover/master/LICENSE
- *Agents* : la CLI (`caprover api`) ; l'API HTTP n'est pas documentée.

### Scaleway

**Serverless (Containers, Functions, Jobs)**
- *Déclare* : le fournisseur Terraform (`scaleway_container`, avec `secret_environment_variables`), la CLI `scw`, ou
  `serverless.yml` par un greffon. https://raw.githubusercontent.com/scaleway/terraform-provider-scaleway/master/docs/resources/container.md
- *Plan* : `terraform plan` seulement.
- *Retour* : ni versions ni retour automatique, selon la page des limites (lue en extrait).
  https://www.scaleway.com/en/docs/serverless-containers/reference-content/containers-limitations/ . On repointe vers
  un tag d'image immuable du registre.
- *Secrets* : variables secrètes sur le conteneur. Secret Manager est un service à part (régional, par projet, sous
  IAM, 64 Ko par secret). https://www.scaleway.com/en/docs/secret-manager/faq/ . Un lien natif entre les deux n'est
  **pas vérifié**.
- *Prix* : 1 € les 100 000 vCPU-s au-delà de 200 000 offertes, et 0,10 € les 100 000 Go-s au-delà de 400 000 ;
  entrées et sorties gratuites. https://scaleway.com/en/docs/serverless-containers/faq . La page des prix donne un
  autre chiffre pour les Go-s **(contradiction)**. Secret Manager : 0,04 € par version et par mois.
- *Licence* : CLI sous Apache-2.0, **réutilisable** ; fournisseur Terraform sous MPL-2.0.
- *Agents* : API REST, CLI, Terraform, et un **MCP officiel** (`scw mcp server serve`, avec `--read-only`).
  https://www.scaleway.com/en/developers/cli/mcp
- *Aperçus* : aucun trouvé.

**Kubernetes Kapsule**
- *Déclare* : des manifestes Kubernetes ou Helm ; la grappe elle-même par Terraform, la CLI ou l'API.
- *Plan* : `kubectl diff` et `--dry-run=server` (de mémoire, sans page lue), plus `terraform plan`.
- *Retour* : `kubectl rollout undo` ne rend que le gabarit de pod ; ni les ConfigMap, ni les Secret, ni les données
  des volumes. https://kubernetes.io/docs/concepts/workloads/controllers/deployment/
- *Secrets* : les Secret de Kubernetes, alimentés par Secret Manager à travers External Secrets ou un pilote CSI.
  https://www.scaleway.com/en/docs/kubernetes/api-cli/external-secrets-kubernetes/
- *Prix* : plan de contrôle partagé gratuit (jusqu'à 150 nœuds), dédié à partir de 80,30 € par mois, nœuds facturés
  comme des instances. https://scaleway.com/en/pricing/containers
- *Faiblesse* : le plan de contrôle gratuit est partagé et borné. https://scaleway.com/en/docs/kubernetes/reference-content/kubernetes-control-plane-offers/

### Les outils d'infrastructure en code

**Terraform** (HashiCorp, IBM)
- *Déclare* : HCL, avec un état par configuration dans un backend, verrouillé si le backend le permet ; les espaces
  de travail sont des états nommés. https://developer.hashicorp.com/terraform/language/state/locking
- *Plan* : `plan -out` écrit un plan opaque ; `-detailed-exitcode` rend 0, 1 ou 2.
  https://developer.hashicorp.com/terraform/cli/commands/plan . Un plan sauvé s'applique sans confirmation, et il est
  refusé si l'état a changé depuis (« stale ») **(tiers : forum)**. https://discuss.hashicorp.com/t/question-on-error-saved-plan-is-stale/52912
- *Retour* : pas de commande ; on réapplique la configuration précédente **(non vérifié : aucune page officielle ne
  le dit)**.
- *Secrets* : une valeur `sensitive` est quand même écrite dans l'état et dans le plan, et l'état local est en clair.
  Les valeurs éphémères (1.10) et les arguments en écriture seule (1.11) restent hors de l'état.
  https://developer.hashicorp.com/terraform/language/manage-sensitive-data
- *Prix* (HCP Terraform) : par ressource et par mois, de 0,10 à 0,99 $. https://www.hashicorp.com/en/pricing
- *Licence* : BUSL 1.1 depuis la 1.6, **écartée**. https://github.com/hashicorp/terraform/blob/main/LICENSE
- *Agents* : `terraform show -json` rend les changements prévus, avec leurs actions.
  https://developer.hashicorp.com/terraform/internals/json-format . Un MCP officiel (registre, espaces de travail,
  exécutions). https://developer.hashicorp.com/terraform/mcp-server
- *Faiblesse* : la détection de dérive est réservée aux offres payantes. https://developer.hashicorp.com/terraform/cloud-docs/workspaces/health

**OpenTofu**
- Les fichiers `.tf` ou `.tofu`, et le même modèle d'état et de plan que Terraform. https://opentofu.org/docs/language/files/
- **Le chiffrement de l'état et du plan côté client** (AES-GCM), avec des clés par phrase de passe ou chez AWS, GCP,
  Azure, OpenBao. Une clé perdue rend l'état irrécupérable. https://opentofu.org/docs/language/state/encryption/
- Les valeurs éphémères et les attributs en écriture seule depuis la 1.11. https://opentofu.org/blog/opentofu-1-11-0
- *Licence* : MPL-2.0, sous la Linux Foundation et au bac à sable de la CNCF, utilisable comme outil externe.
  https://github.com/opentofu/opentofu , https://www.cncf.io/projects/opentofu/
- *Agents* : la même CLI ; pas de MCP officiel trouvé.

**Pulumi**
- *Déclare* : un programme (TypeScript, Python, Go, .NET, Java, YAML) avec `Pulumi.yaml`. L'état est dans Pulumi
  Cloud par défaut, ou dans S3, GCS, Azure, Postgres ou un dossier local. https://www.pulumi.com/docs/iac/concepts/state-and-backends/
- *Plan* : `pulumi preview --diff`. Un aperçu simple n'engage pas `pulumi up` ; `pulumi up --plan` s'en tient au plan
  sauvé et échoue s'il s'en écarte, mais c'est **expérimental**. https://www.pulumi.com/docs/iac/concepts/update-plans/
- *Retour* : aucun automatique ; on revient sur le code et on relance `up`. https://www.pulumi.com/docs/iac/support/faq/
- *Aperçus* : natifs. Une pile de revue naît à l'ouverture d'une PR et meurt à la fusion.
  https://www.pulumi.com/docs/pulumi-cloud/deployments/review-stacks/
- *Secrets* : chiffrés dans l'état et la configuration, par un fournisseur au choix (Pulumi Cloud, phrase de passe,
  KMS, Vault) ; Pulumi ESC pour les secrets partagés. https://www.pulumi.com/docs/iac/concepts/secrets/
- *Prix* : gratuit, puis 40 et 400 $ par mois selon le nombre de ressources. https://www.pulumi.com/pricing.md
- *Licence* : moteur et CLI sous Apache-2.0, **réutilisable**. https://github.com/pulumi/pulumi
- *Agents* : l'Automation API (le moteur piloté depuis un programme). https://www.pulumi.com/docs/iac/automation-api/ .
  Un MCP hébergé (piles, ressources, politiques). https://www.pulumi.com/docs/ai/mcp-server/ . Et **Neo, leur propre
  agent**, qui ouvre des PR que le flux habituel applique. https://www.pulumi.com/docs/pulumi-cloud/neo/

**Nomad** (HashiCorp, IBM)
- *Déclare* : des jobs en HCL, l'état dans la grappe (Raft).
- *Plan* : `nomad job plan` fait tourner l'ordonnanceur à vide et montre un diff ; `job run -check-index` refuse si
  le job a changé entre-temps, sans garantir le même placement. https://developer.hashicorp.com/nomad/commands/job/plan
- *Retour* : **le seul vrai**. `nomad job revert` crée une nouvelle version avec la configuration d'une ancienne.
  https://developer.hashicorp.com/nomad/commands/job/revert . `update { auto_revert }` revient seul à la dernière
  version stable si le déploiement échoue, avec des canaris. https://developer.hashicorp.com/nomad/docs/job-specification/update
- *Secrets* : les Nomad Variables (chiffrées, mais la clé racine reste sur les serveurs), et Vault par identité de
  charge. https://developer.hashicorp.com/nomad/docs/concepts/variables
- *Licence* : BUSL 1.1 depuis la 1.7, **écartée**. https://github.com/hashicorp/nomad/blob/main/LICENSE
- *Agents* : une API HTTP ; pas de MCP officiel.

**Atlantis**
- *Déclare* : `atlantis.yaml` (projets, workflows, règles d'apply). https://www.runatlantis.io/docs/repo-level-atlantis-yaml
- *Plan* : le plan tourne sur la PR et `atlantis apply` est un commentaire. Les exigences avant l'apply sont
  l'approbation, une PR fusionnable et une branche de base qui n'a pas bougé. https://www.runatlantis.io/docs/command-requirements
  Chaque dossier est verrouillé du plan jusqu'à la fusion. https://www.runatlantis.io/docs/locking
- *Retour* : aucun ; on revient sur le commit et on réapplique.
- *Secrets* : les identifiants vivent sur le serveur. Une PR malveillante peut les exfiltrer **pendant le plan**, même
  avec l'approbation exigée pour l'apply. https://www.runatlantis.io/docs/security
- *Prix* : gratuit. *Licence* : Apache-2.0, **réutilisable**. https://github.com/runatlantis/atlantis

**Spacelift**
- *Déclare* : des piles (interface, API ou Terraform), `.spacelift/config.yml`, et des politiques en Rego (connexion,
  plan, approbation, déclenchement…). https://docs.spacelift.io/concepts/policy
- *Plan* : des exécutions « proposées » sur chaque PR ; les politiques de plan refusent ou avertissent sur les
  changements prévus. https://docs.spacelift.io/concepts/run/proposed
- *Retour* : l'état peut revenir à une version précédente (gardée 30 jours), sous conditions.
  https://docs.spacelift.io/vendors/terraform/state-management . Spacelift conseille d'avancer par commit de retour.
- *Secrets* : en écriture seule, lus seulement par les exécutions. https://docs.spacelift.io/concepts/configuration/environment
- *Prix* : gratuit pour 2 utilisateurs, puis à partir de 399 $ par mois. La détection de dérive demande l'offre
  Business. https://spacelift.io/pricing , https://docs.spacelift.io/concepts/stack/drift-detection
- *Licence* : SaaS propriétaire.
- *Agents* : un MCP hébergé, avec la simulation de politique et des écritures en GraphQL.
  https://docs.spacelift.io/concepts/intelligence/spacelift-mcp

### Les coffres de secrets

**Infisical**
- *Déclare* : `.infisical.yaml` (projet, environnement par défaut, branche git → environnement) ; injection par
  `infisical run -- <commande>`. https://infisical.com/docs/cli/project-config
- *Retour* : des commits par environnement et par dossier, que l'on annule un à un ou auxquels on revient (offre Pro).
  https://infisical.com/docs/documentation/platform/pit-recovery
- *Chiffrement* : côté serveur, pas de bout en bout. AES-256-GCM, avec une chaîne de clés (racine ou HSM, puis KMS
  interne, puis une clé par organisation et par projet), et un KMS externe possible. https://infisical.com/docs/internals/security
- Les secrets dynamiques et la rotation complète sont dans l'offre Advanced. Synchronisations sortantes et opérateur
  Kubernetes. https://infisical.com/docs/documentation/platform/dynamic-secrets/overview
- *Prix* : par identité, humaine ou machine : gratuit jusqu'à 5, puis 20 ou 40 $ par mois. https://infisical.com/pricing
- *Licence* : MIT sauf les dossiers `ee/`, sous licence propriétaire. Le cœur est **réutilisable** ; `ee/` est
  **écarté**. https://github.com/Infisical/infisical/blob/main/LICENSE
- *Agents* : CLI, API, Terraform, MCP (`@infisical/mcp`). https://npmjs.com/package/@infisical/mcp

**Doppler**
- *Déclare* : un `doppler.yaml` facultatif ; injection par `doppler run` **(extrait de recherche)**.
- *Retour* : « Rollback Changes » sur le journal d'une configuration, dans les offres Team et Enterprise.
  https://docs.doppler.com/docs/versioning
- *Chiffrement* : côté serveur, par jetons, AES-256-GCM et une clé par espace enveloppée par un KMS sur HSM.
  https://docs.doppler.com/docs/security-fact-sheet
- *Aperçus* : des configurations de branche qui héritent d'une racine. https://docs.doppler.com/docs/branch-configs
- *Prix* : par utilisateur (gratuit pour 3, puis 8 $ ; 21 $ en Team) ; les identités machine et IA sont gratuites.
  https://www.doppler.com/pricing
- *Licence* : service propriétaire, CLI sous Apache-2.0.
- *Agents* : un MCP expérimental, dont le `--read-only` n'est pas appliqué. https://docs.doppler.com/docs/mcp

## Le tableau d'ensemble

| Outil | Plan avant d'appliquer | Retour en arrière | Aperçus par PR | Licence |
|---|---|---|---|---|
| Qovery | oui, par Terraform | version redéployée ; variables non dites ; bases à part | oui, données non clonées | propriétaire (moteur GPL, écarté) |
| Coolify | non | image gardée sur le serveur | oui, base neuve et vide | Apache-2.0 |
| Railway | oui (IaC 2026) | image + variables, volumes exclus | oui, bases vides | propriétaire |
| Render | à la création seulement | image + variables, disques exclus | oui (Pro) | propriétaire |
| Fly.io | non | image seule | par action GitHub | propriétaire |
| Kamal | **non** | image encore sur l'hôte | non | MIT |
| Dokku | non | par image ou git, sans commande | par action GitHub | MIT |
| CapRover | non | image seule, dit | non | Apache-2.0 |
| Scaleway serverless | par Terraform | aucun natif | non | CLI Apache-2.0 |
| Kapsule | `kubectl diff` | gabarit de pod seul | à construire | — |
| Terraform | oui, plan sauvé | réappliquer | espaces de travail | BUSL, écarté |
| OpenTofu | oui, plan sauvé et chiffrable | réappliquer | idem | MPL-2.0 (outil externe) |
| Pulumi | aperçu ; plan engageant expérimental | revenir sur le code | piles de revue | Apache-2.0 |
| Nomad | oui, ordonnanceur à vide | **revert, et auto_revert** | non | BUSL, écarté |
| Atlantis | plan sur la PR | revenir sur le commit | plan par PR | Apache-2.0 |
| Spacelift | exécutions proposées + politiques | état précédent (30 j) | plan par PR | propriétaire |

## Ce que t0w3r reprend

- **Le plan sauvé qui engage** (Terraform, OpenTofu) : on applique exactement ce qui a été montré, et c'est refusé
  si l'état a bougé entre-temps (le `check-index` de Nomad, l'« undiverged » d'Atlantis). Notre carte d'accord porte
  l'empreinte du plan joué à vide, et l'apply la vérifie.
- **Le retour automatique sur échec de santé** (`auto_revert` de Nomad) et le retour qui reprend la configuration
  avec l'image (Railway, Render).
- **Les secrets en écriture seule** (Qovery, Fly, Spacelift, les variables « scellées » de Railway) et le chiffrement
  par enveloppe (Infisical, Doppler), comme la vision le prévoit déjà.
- **Les aperçus par PR**, nés à l'ouverture et morts à la fusion (Qovery, Render, les piles de revue de Pulumi), avec
  un amorçage déclaré des données plutôt qu'une copie.
- **La porte d'entrée de Kamal** : SSH et Docker, rien de plus, un registre local possible. Et celle de Coolify : un
  compose avec quelques variables convenues.
- **Le MCP en lecture seule par défaut** (Qovery, Scaleway, Railway local), les écritures allumées explicitement.
- **Les politiques de plan** (Spacelift) : nos règles pour les agents, déclarées, refusent ou avertissent sur un
  plan avant toute carte.

## Ce que t0w3r évite

- **Une valeur secrète dans une sortie**, comme `kamal config` qui imprime les secrets, ou un `sensitive` de
  Terraform qui finit en clair dans l'état. Chez nous, les poignées et la relecture des sorties de la vision.
- **Un retour qui laisse croire qu'il couvre tout.** Partout, les données restent où elles sont sans que l'écran le
  dise. Nous l'écrivons dans le plan et dans la carte.
- **Une synchronisation automatique sans aperçu** (Render), et une suppression silencieuse quand on retire une
  ressource. Chez nous, rien ne s'applique sans plan joué à vide.
- **Du code exécuté pendant le plan avec les identifiants de production** (Atlantis). Notre jeu à vide n'a que des
  droits de lecture.
- **Les fonctions de sûreté réservées à l'offre chère** (la dérive chez HCP Terraform et Spacelift, les retours
  d'Infisical et de Doppler) : chez nous, le plan, le retour et la trace sont dans toutes les formules.
- **Les licences BUSL et GPL** comme dépendance (Terraform, Nomad, le moteur de Qovery).
- **Un MCP dont le mode lecture seule n'est pas appliqué** (Doppler).

## Où nos agents font une vraie différence

Les autres ont un MCP, et deux ont un agent (Qovery, avec sa compétence pour agent de code ; Pulumi, avec Neo). Mais
ces MCP donnent à un agent extérieur les mêmes boutons qu'à un humain, sans plan ni trace propre, et Neo s'arrête à
ouvrir des PR. Ce qui manque partout, et que rag3weaver a déjà en partie :

1. **Le plan joué à vide, lisible, pour un déploiement d'application.** Personne parmi les PaaS et les outils
   auto-hébergés ne montre avant d'appliquer ce qui va changer sur la machine. Notre jeu à vide des graphes le donne :
   conteneurs, digests, ports, routes, variables par nom, secrets en références, ce qui ne bouge pas, le point de
   retour, et le coût estimé.
2. **La carte d'accord, liée au plan.** Elle porte l'empreinte de ce qui a été montré, et une règle déclarée dit ce
   qui passe sans elle (« ce qui n'est pas la production »). C'est le « sceau sur la porte » de la maquette.
3. **Le retour en arrière complet et honnête** : image, configuration et version des secrets ensemble, les données
   exclues et dites ; un retour automatique sur échec de santé à la Nomad.
4. **La trace par tâche d'agent** : qui a demandé, quel agent, quel pas, ce qui a tourné, ce que ça a coûté (nect4r),
   cherchable. Kong sait qui a dépensé ; aucun outil de déploiement ne sait quel travail a fait quoi.
5. **Tenir, pas seulement déployer** : les rendez-vous déclarés (certificats, mises à jour, sauvegardes) et le rapport
   de nuit (« Vos agents travaillent toute la nuit. Le matin, vous savez tout. »). Nulle part ailleurs ce n'est un
   agent qui le fait et qui le raconte.
6. **Les secrets jamais vus par l'agent** : des poignées, et les sorties relues pour masquer toute fuite (règle des
   fenêtres de `k` caractères, dans la vision). Les MCP de Doppler et d'Infisical donnent les valeurs à l'agent.
7. **Une seule déclaration du conteneur à la GPU, sur plusieurs fournisseurs**, quand t0w3r ira au-delà de la
   machine par SSH. Scaleway a un MCP officiel qu'un adaptateur pourra piloter, en lecture seule d'abord.

## La cible de la démo v1

**Docker sur une machine du client, par SSH, à la Kamal.** Arrêté avec t0w3r-main le 2 décembre (`01-le-plan.md`).

- **Pourquoi** : la machine n'a besoin que de SSH, Docker, les ports 80 et 443 et un registre, local s'il le faut
  (sources Kamal plus haut). Aucun compte cloud à brancher. Le plan s'y lit en diff, et le retour sur une image
  précédente s'y montre sans toucher aux données.
- **Kamal sert de référence MIT, pas de dépendance.** Il ne montre rien avant d'appliquer : c'est la place exacte de
  notre plan joué à vide. kamal-proxy, même licence, peut servir de modèle pour les routes.
- **Écartées pour la v1** :
  - une VM ou le serverless Scaleway, qui demandent le compte du client ; Serverless Containers n'a ni versions ni
    retour automatique ;
  - Kapsule, trop lourd pour une démo ;
  - Nomad, sous BUSL.
- **En entrée, un Dockerfile ; un compose ensuite**, avec des variables convenues à la manière de Coolify.

## Ce qui reste à vérifier

- Si `kamal rollback` remet l'env d'avant ou garde celui qui est sur l'hôte. À essayer sur une machine plutôt qu'à
  lire.
- La licence du moteur de Qovery, sur son fichier LICENSE.
- Les pages de Scaleway lues directement (elles ont répondu 403), et ses tarifs en Go-s, qui se contredisent.
- La date de fin de `railway.json`, qui diffère d'une page à l'autre, et ce que le retour de Railway reprend
  exactement (deux pages se contredisent).
- Le texte de `ee/LICENSE` chez Infisical.
- Si les MCP de Terraform et de Spacelift peuvent lancer et confirmer une exécution.
