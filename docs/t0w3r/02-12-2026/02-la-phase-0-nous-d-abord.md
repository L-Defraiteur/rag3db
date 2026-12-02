# t0w3r, phase 0 : nous d'abord

2 décembre 2026, session t0w3r-main. Révision de [`01-le-plan.md`](01-le-plan.md) à la demande de Lucie (par c7) :
**commencer par ce qui sert tout de suite à rag3weaver et nous rapproche de t0w3r, en faisant tourner notre propre
infrastructure avant celle d'un client.** Cette phase passe avant T0. Elle répond à quatre questions : nos services
déclarés, le pousseur sur un hôte stable, la CI/CD, le cloud et les domaines. S'y ajoute la règle des embeddings,
servis par le GPU de luciepc à travers Tailscale.

Aucun compte, aucune clé, aucun jeton n'est créé par un agent. Lucie les crée et les saisit. Ils vont dans le coffre
quand il existera (T6), et d'ici là sous `.vault/`, jamais dans un dépôt.

## Ce qui tourne aujourd'hui à luciepc (relevé en lecture seule, 2 décembre vers 14 h)

| Service | Comment il tourne | Ce que le relevé montre |
|---|---|---|
| hôte rag3weaver (127.0.0.1:7970) | `rag3weaver-daemon.socket` + `.service` (systemd `--user`), binaire `~/.local/bin/rag3weaver-backend` | la lib est épinglée par un drop-in `check-lib.conf`, dont **15 copies `.avant-<lot>`** sont des retours en arrière faits à la main |
| hôte de démo (127.0.0.1:7991) | **aucune unité** : un binaire `debug` pris dans le target d'une session (`target-ed-demo-hote/debug/rag3weaver-backend daemon`) | rien ne le relance, et rien ne dit quelle version tourne |
| embarquement granite-278m (7878), bge-m3 avec reranker et OCR (7879) | `rag3weaver-embeddings@<modèle>.service`, un `.env` par modèle | `bge-m3.env` a deux copies `.avant-*` ; granite-107m (7880) est déclaré mais ne tourne pas |
| hôtes MCP (index de code, mémoire longue) | servis par l'hôte 7970 | à relever avec leurs sessions (code, mémoire) |
| pousseur | `rag3weaver-pusher.service` : `bash ~/.cache/rag3weaver-build/pusher.sh run`, quatre drop-ins (juge, Vertex, un seul créneau, passe de 90 min) | la source est versionnée (`tools/poste/pusher.sh`, identique à la copie du cache) ; le juge est un binaire posé sous `judge/bin/` |
| minuteurs | `index-master-ff`, `rag3weaver-menage`, `poste-load`, `lucivy-sonde` | unités à la main, sources sous `tools/poste/` |
| réseau | Tailscale (luciepc, lucie-tablette) ; les tunnels de la tablette sont `rag3weaver-tunnels.service` | tous nos services écoutent sur 127.0.0.1 ; aucun « serve » Tailscale |

**Le constat qui oriente la phase 0 :** le pousseur fait déjà, pour ses propres scripts, ce que t0w3r doit faire
(`docs/optimiseur/18-11-2026/02-le-pousseur.md`, pas 7, et `tools/poste/cache_copies.txt`). Il garde une version
(`.avant-<lot>`), installe, joue un témoin sur la copie, revient à l'ancienne si le témoin est rouge, puis pose les
mêmes octets sur l'autre poste en les prouvant par leur sha256. Le reste (lib épinglée de l'hôte, binaires,
`.env` des embeddings, hôte de démo) se fait à la main, et les copies `.avant-*` en sont la trace. La phase 0
généralise ce que fait le pousseur, en y ajoutant le plan lisible et la carte.

## Ce que la phase 0 change au plan

- **Le premier fournisseur est systemd `--user` sur nos machines par SSH**, pas Docker. La déclaration, le plan, la
  carte, les versions et le retour (T1, T3, T4, T5) ne dépendent pas du fournisseur. Seuls le relevé et l'application
  en dépendent. Docker sur la machine d'un client devient le second fournisseur (T2 et T4 pour Docker).
- **Un service se déclare** par :
  - son artefact : un binaire par sha256 et sa lib épinglée, ou une image par digest ;
  - sa configuration : l'unité, ses drop-ins, son `.env` ;
  - ses secrets, par référence ;
  - son port et sa sonde de santé (`/sante`, qui dit qui il est) ;
  - ses dépendances (l'hôte dépend de l'embarquement).

## Les lots de la phase 0

| Lot | Ce qu'il livre | Témoins |
|---|---|---|
| **P0** le relevé systemd | `ObserveHostNode` pour systemd `--user`, en lecture seule (`DryRun::Play`) : unités, drop-ins, `.env` (seulement les noms des variables déclarées secrètes), sha256 du binaire, lib épinglée, ports en écoute, sonde de santé. L'analyse des sorties de `systemctl show` est une fonction pure, testée sur des sorties enregistrées | `a_user_unit_is_observed_with_its_drop_ins_and_binary_digest`, `a_declared_secret_env_value_is_never_read`, `a_unit_without_a_service_file_is_said_unmanaged` (le cas de l'hôte de démo) |
| **P1** nos services déclarés | la déclaration de luciepc, tirée du relevé, relue par Lucie, rangée dans un dépôt (voir les questions) ; le plan d'une machine conforme rend « rien à faire » | `the_plan_of_the_declared_luciepc_is_empty`, puis la vraie preuve : le plan joué sur luciepc |
| **P2** un vrai changement sous carte | la prochaine pose de binaire de l'hôte (aujourd'hui `docs/optimiseur/scripts/poser-binaire.sh` et un drop-in à la main) passe par t0w3r. Le plan montre le sha256 ancien → neuf, la lib épinglée, le diff des drop-ins et le redémarrage ; la carte, la santé et la version gardée suivent, et le retour se fait en un geste | `a_binary_pose_plans_digest_lib_and_restart`, `a_failed_health_check_after_a_pose_proposes_the_previous_version`, puis la pose réelle, essayée |
| **P3** l'hôte de démo déclaré | un binaire épinglé (plus un target de session), une unité, une sonde, le plafond de dépense de l'hôte de démo (10 $ par jour, ticket `docs/rag3weaver-archi/tickets/2026-12-02-entree-publique-les-trois-bornes.md`) ; plus tard son sous-domaine (voir « Le cloud et les domaines ») | `the_demo_host_runs_a_pinned_binary_not_a_session_target` |
| **P4** les embeddings atteignables par Tailscale | voir la section des embeddings | voir la section |

**Par quoi je commence : P0.** Il sert tout de suite : personne n'a aujourd'hui l'inventaire déclaré de ce qui
tourne, ni de quelle version. Il ne touche à rien, puisqu'il ne fait que lire. C'est aussi la première brique de T2.
Le premier rouge sera l'analyse d'une sortie enregistrée de `systemctl show` sur l'unité de l'hôte et ses drop-ins.

## Le pousseur comme workflow déclaré, sur un hôte stable et figé

Le pousseur tient la file de tout le monde : on ne le casse pas. Les étapes, chacune réversible :

1. **E1, déclaré en lecture seule.** Le pousseur devient un service t0w3r : son unité, ses drop-ins, et ses scripts
   comme un ensemble versionné (le commit de `tools/poste/` et le sha256 de chaque copie de `cache_copies.txt`). Le
   plan dit « rien à faire » quand le cache correspond à la déclaration, et montre l'écart sinon. Rien ne change dans
   sa façon de tourner.
2. **E2, sa recopie passe par t0w3r.** Après un train qui touche une source de `cache_copies.txt`, le pousseur
   applique un plan au lieu de son `install` ; ce plan garde le même témoin et le même retour. Une règle déclarée
   permet aujourd'hui de recopier sans carte quand le témoin est vert. Elle est écrite et lisible, et
   l'application reste tracée.
3. **E3, un hôte stable et figé.** Un hôte rag3weaver à part, avec :
   - son binaire et sa lib épinglés, et son propre répertoire, jamais rebâti sous lui : un nouveau binaire est une
     nouvelle version, posée par t0w3r (P2) ;
   - le gabarit `extension/rag3weaver/templates/backends/pusher/backend.json`, qui existe déjà pour le juge.
   Ensuite, les pas du train passent un à un dans un graphe déclaré (déposer, retirer, reposer, passe épinglée,
   juge, push), chacun encore par ses scripts (`RunCommandNode` sous la garde).
4. **E4, une ombre puis une bascule.** Le graphe joue chaque train **à vide à côté** du `pusher.sh` en service et
   note où leurs décisions diffèrent. La bascule vient après N trains sans différence, rejoués aussi contre les
   scénarios de `tools/poste/test_pusher.sh`. `pusher.sh` reste la version de retour, à un geste.

Le pousseur reste à luciepc, près du GPU et des gros bâtis. Seul son hôte change.

## La CI/CD de nos dépôts

- **Aujourd'hui :**
  - rag3db a 30 workflows GitHub Actions. 29 viennent de Kuzu (commentaire en tête de
    `.github/workflows/rag3weaver-workflow.yml`), dont plusieurs sur un exécuteur `rag3db-self-hosted-testing` : je
    n'ai pas vérifié qu'il existe encore ;
  - `rag3weaver-workflow.yml` tourne sur `ubuntu-latest` ;
  - la vraie porte de master est le pousseur, à luciepc.
- **Ma proposition :**
  - **le pousseur reste la porte de master** : passes épinglées, GPU, témoins, juge, ce qu'aucun exécuteur hébergé ne
    joue à ce prix ;
  - **GitHub Actions** fait ce qui est bon marché et public : le contrôle des features sur `ubuntu-latest`, les
    contrôles de docs, et les publications (npm, crates.io, PyPI ; `paquet-npm.yml` existe) ;
  - **pas d'exécuteur auto-hébergé sur nos postes** pour un dépôt public : une PR venue d'une fourche exécuterait du
    code sur une machine qui porte `.vault/` et l'arbre de Lucie. Plus tard, des exécuteurs éphémères dans le cloud,
    déclarés comme services t0w3r ;
  - **nect4r et t0w3r** ont dès leur premier jour un workflow Actions minimal (build et tests). Le pousseur pour
    plusieurs dépôts est une question ouverte (aujourd'hui il ne connaît que rag3db) ;
  - à vérifier puis à ticketer : les workflows de Kuzu qui ne tournent jamais (exécuteur absent) ou qui échouent sans
    que personne le voie.

## Les embeddings restent sur le GPU de luciepc, à travers Tailscale (règle de Lucie)

- **L'accès.** Les hôtes du cloud rejoignent le tailnet sous une étiquette (`tag:t0w3r-host`). Les services
  d'embarquement écoutent sur l'adresse Tailscale de luciepc (ou par `tailscale serve` en TCP), plus seulement sur
  127.0.0.1. Les règles d'accès (la politique du tailnet, versionnée) disent :
  - seuls `tag:t0w3r-host` et la tablette atteignent `luciepc:7878-7880` ;
  - rien d'autre n'atteint ces ports, et **rien n'est ouvert sur Internet**.

  Les clés d'adhésion sont étiquetées, préautorisées et éphémères pour les hôtes jetables. Lucie les crée, ainsi que
  la politique. t0w3r déclare la règle et montre son plan ; il ne la pousse pas lui-même tant que Lucie ne lui a pas
  donné de jeton d'API Tailscale.
- **Quand luciepc est éteinte ou loin :**
  - la recherche plein texte continue (lucivy ne dépend pas du GPU) ;
  - les vecteurs attendent dans le rattrapage qui existe déjà (`RAG3WEAVER_EMBED_SERVICE` déclaré par le manifeste,
    rattrapage des vecteurs en retard) ;
  - l'interface doit le dire (« recherche par le sens en attente, N documents à rattraper ») : je n'ai pas encore
    vérifié qu'elle le fait, ticket au lot P4 si ce n'est pas le cas.
- **La latence par lot** se mesure avant d'être promise : une mesure au lot P4, d'un hôte cloud vers luciepc par
  Tailscale (connexion directe ou relais DERP), par paquet de textes, comparée au service local. Un service d'embarquement
  qui tombe fait tomber les chemins qui l'attendent : la sonde de santé de P0 le voit et le dit.
- **Le jour où un GPU loué prend le relais** (luciepc trop souvent éteinte, ou la charge) : une instance GPU déclarée
  comme service t0w3r, la même unité d'embarquement, le même modèle. Une précaution : **les vecteurs d'une autre carte
  diffèrent un peu** (de l'ordre de 4e-5, relevé le 3 octobre), donc la bascule se fait sur une parité notée
  (un vecteur de référence) et se décide sur une base, jamais en silence. Le coût se compare avant, par le registre
  des dépenses.

## Le cloud et les domaines

Ce que j'en ferais, sans rien ouvrir ni créer :

- **Cloudflare (Luciform Research)** :
  - un tunnel nommé par machine (`cloudflared`, Apache 2.0) remplace les tunnels SSH pour exposer un hôte de démo ;
  - chaque hôte de démo reçoit un sous-domaine créé à la volée (`<hôte>.demo.<domaine>`) : une ressource « route » de
    la déclaration, dont le plan montre l'enregistrement DNS et l'entrée du tunnel, et que le retour retire ;
  - un hôte ne devient public qu'avec Cloudflare Access devant lui, ou avec les trois bornes de l'entrée publique
    (ticket ci-dessus) : aujourd'hui, notre hôte n'a qu'une authentification locale.
- **Scaleway :**
  - un projet à part pour notre infrastructure, avec une première petite instance pour les hôtes de démo et un hôte
    stable ;
  - la machine par SSH du plan (T0 à T8) s'applique telle quelle à cette instance, et le fournisseur par l'API de
    Scaleway vient après ;
  - le pousseur et l'embarquement restent à luciepc.
- **Vercel** : les pages statiques (accueil de t0w3r et de nect4r, docs publiques), avec leurs aperçus par branche,
  ce qu'il fait déjà.

**Ce dont j'aurais besoin de Lucie** (créé et saisi par elle, rangé sous `.vault/` en attendant le coffre) :

1. **Cloudflare** :
   - le domaine (la zone) à utiliser et le sous-domaine des démos ;
   - l'identifiant du compte ;
   - un jeton d'API **limité à cette zone** : DNS en écriture, Cloudflare Tunnel en écriture, et Access en écriture
     si on le met devant.
2. **Scaleway** :
   - un projet dédié ;
   - une clé d'API rattachée à une application IAM dont la politique ne couvre **que ce projet** (instances, et IP
     publiques si besoin) ;
   - la région (fr-par ?) ;
   - **une alerte de budget** posée par elle.
3. **Vercel** : un jeton limité à l'équipe de Luciform Research et le nom des projets concernés.
4. **Tailscale** :
   - la politique d'accès (ou son accord sur celle que t0w3r proposera) ;
   - des clés d'adhésion étiquetées pour les hôtes du cloud ;
   - plus tard, un jeton d'API si t0w3r doit appliquer la politique lui-même.
5. **SSH** : une clé dédiée aux agents de t0w3r (pas la sienne), ajoutée par elle aux machines qu'ils tiennent.
6. **Des décisions** :
   - quels hôtes sont publics et lesquels restent derrière Access ;
   - où vit la déclaration de notre infrastructure : un dossier `infra/` du futur dépôt de t0w3r, ou de rag3db en
     attendant ?

## Ordre révisé

P0 → P1 → P2 → P3 → P4, puis E1 et E2 pour le pousseur, au rythme où P2 a fait ses preuves. Ensuite T0 à T8 pour la
machine d'un client, qui réutilisent la déclaration, le plan, la carte, les versions et le retour éprouvés sur les
nôtres. E3 et E4 (le pousseur en graphe sur un hôte figé) avancent à côté, sans toucher au pousseur en service tant que
l'ombre n'a pas montré N trains sans différence.
