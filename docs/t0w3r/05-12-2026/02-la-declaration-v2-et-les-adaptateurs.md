# La déclaration v2 et les adaptateurs d'hébergeurs : note de conception

5 décembre 2026, session t0w3r-main. Deux demandes de Lucie la motivent. D'abord, une console qui offre d'abord ce
qu'offre un PaaS, avec un formulaire « nouveau service » généré depuis le schéma de la déclaration. Ensuite, des
hébergeurs pilotés par leur API, dans cet ordre : **Google Cloud Run** pour nous (projet `lr-hub-472010`), puis
Scaleway, Hetzner, et luciepc en hébergeur local. Cette note précède le premier rouge.

## La déclaration v2 : un fichier par projet × environnement

C'est le même découpage que les cases du coffre :

```json
{
  "version": 2,
  "project": "luciform",
  "environment": "prod",
  "target": { "adapter": "cloud-run" },
  "services": { "<nom>": { "…": "le service commun ci-dessous" } },
  "provider": { "cloud-run": { "gcp_project": "lr-hub-472010", "region": "europe-west1" } }
}
```

**Le service commun**, sans aucun champ propre à un hébergeur. Chaque groupe correspond à une étape du formulaire
(`x-step`) :

| Étape | Champs |
|---|---|
| `source` | une source parmi `git {repository, branch, root}`, `image {reference, digest}` (le digest épingle), `binary {path, sha256, libraries}` (machines brutes) |
| `build` | avec `git` seulement : `{mode: dockerfile \| auto, dockerfile_path, build_command, start_command}` |
| `network` | `ports [{port, protocol, exposure: public \| internal}]`, `domain` (proposé : `<service>.<env>.<projet>.<zone>`), `health {path, port, interval_s}` |
| `resources` | `cpu_millis`, `memory_mib`, `instances {min, max}` |
| `environment` | `variables {NOM: valeur}` et `secrets {NOM: secret://vault/<projet>/<env>/<NOM>[@v]}` |

- **`role`** : `web`, `worker`, `cron` (qui porte alors un `schedule`) ou `database`, que viendra tenir Cloud SQL. Le
  rôle dit ce qu'est le service ; l'adaptateur dit où il tourne. Ce sont deux axes distincts.
- **Les extras d'un hébergeur** sont à part, par service : `extras: {"systemd": {units, drop_ins, environment_files},
  "cloud-run": {…}}`. Ils ne sont jamais dans le tronc commun. La v1 de P1 (systemd à plat) se lit encore, et elle se
  convertit en v2 avec `target.adapter = "systemd"`. `luciform-infra/hosts/luciepc.json` passera en v2 par un commit à
  part.
- **Une variable en clair** est permise, puisqu'un PaaS en a besoin (`PORT`, `RUST_LOG`). Elle est refusée si sa valeur
  ressemble à un secret (les motifs de `templates/secrets/patterns.json`) : le refus nomme la variable et propose une
  poignée. Le relevé d'une machine, lui, garde la règle de P0 : toute valeur lue est secrète par défaut.

**Systemd et conteneur partagent donc une même déclaration de service.** Seuls la `source` et les `extras` diffèrent.

## Le schéma JSON, tiré des types

- Il est **écrit dans rag3weaver**, tiré des types Rust (`schemars`, MIT ou Apache-2.0), et posé en
  `templates/infra/declaration.schema.json`.
- Chaque champ porte `title`, `description` (l'aide), `default`, `enum`, `pattern` ou `minimum`, et `x-step`.
- Un témoin vérifie que le fichier posé est exactement celui que les types engendrent : une seule vérité.
- Le front de t0w3r, les menus de l'agent et `t0w3r service create` lisent ce fichier. Ils ne le recopient pas.

## Le trait d'adaptateur

```rust
trait InfraAdapter {
    fn name(&self) -> &'static str;                                   // "cloud-run", "systemd", …
    fn read(&self, d: &Declaration) -> Result<Observed, String>;      // l'état lu par l'API, en lecture seule
    fn plan(&self, d: &Declaration, o: &Observed) -> Plan;            // pur : le diff, avec son empreinte
    fn apply(&self, p: &Plan, accord: &Accord) -> Result<Applied, String>;   // l'accord porte l'empreinte du plan
    fn way_back(&self, d: &Declaration, to: &Revision) -> Result<Plan, String>; // un retour est un plan, rejoué à blanc
}
```

- `plan` ne touche à rien. `apply` refuse si l'empreinte de l'accord n'est pas celle du plan, ou si l'état relu a
  bougé depuis le plan.
- `SystemdReadNode` (P0) devient le `read` de l'adaptateur `systemd`, sous ses hôtes accordés.

## Cloud Run d'abord

- **L'API** : Cloud Run Admin v2 en REST, avec les jetons de `gcp_auth` (déjà là pour Vertex).
- **Un service déclaré devient un service Cloud Run** : image ou source, ports, variables, ressources, instances min et
  max. Le domaine passe par un mappage de domaine, ou par Cloudflare plus tard.
- **Les secrets** : `secret://vault/<projet>/<env>/<NOM>@v` correspond à une version **précise** de Secret Manager,
  jamais à `latest`. C'est la règle de l'épinglage : la version lue au plan est celle qui est injectée.
- **Le retour en arrière** suit le modèle natif de Cloud Run : chaque déploiement est une révision gardée, et revenir,
  c'est envoyer le trafic à la révision précédente. Cette révision porte l'image, la configuration et les versions de
  secrets ensemble, ce qui est exactement notre retour de `01-le-plan.md`.

## Les témoins, contre un faux Cloud Run

Un serveur local enregistré répond comme l'API. **Aucune ressource réelle n'est créée et rien n'est dépensé sans le
« oui » de Lucie.** L'adresse de l'API est déclarée, et les témoins refusent `*.googleapis.com`.

- `a_new_service_is_planned_as_a_cloud_run_service_to_create`
- `an_image_digest_change_plans_a_new_revision`
- `a_secret_handle_maps_to_a_pinned_secret_manager_version_never_latest`
- `apply_without_an_accord_for_this_plan_changes_nothing`
- `the_way_back_plans_traffic_to_the_previous_revision`
- `no_test_reaches_a_real_google_endpoint`

## Les lots

| Lot | Ce qu'il livre |
|---|---|
| D1 | les types v2, la lecture de la v1, le schéma tiré des types et son témoin |
| D2 | le trait `InfraAdapter`, `plan` pur et son empreinte, l'adaptateur `systemd` (lecture et plan) |
| D3 | l'adaptateur `cloud-run` : lecture et plan contre le faux |
| D4 | `apply` sous accord, contre le faux |
| D5 | le retour par les révisions, contre le faux |
| D6 | un premier essai réel, sur le « oui » de Lucie, avec le compte de service qu'elle aura créé |

## Ce que Lucie crée, et une question

Le compte de service qui déploie, avec les rôles proposés par c7 : Cloud Run Admin sur le projet, Secret Manager Secret
Accessor, Service Account User.

**Une question** : écrire une version dans Secret Manager (passer du coffre à Google) demande plus que l'accès en
lecture (`secretVersionAdder`). Je propose **deux identités** :
- le déployeur ne fait que référencer des versions ;
- la synchronisation du coffre vers Secret Manager a sa propre identité, qui n'ajoute que des versions.

Ainsi, un déploiement ne peut jamais réécrire un secret.
