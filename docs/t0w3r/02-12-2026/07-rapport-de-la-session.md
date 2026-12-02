# Rapport de la session t0w3r-main, 2 décembre 2026

Session ouverte le 2 décembre à 13 h 30 pour **t0w3r** (rag3weaver qui tient l'infrastructure déclarée), arrêtée à
18 h 55 par la pause générale de Lucie, jusqu'au vendredi 4 décembre au soir. L'étude des outils établis est de la
session t0w3r-2 (pages 00 et 03).

## Ce qui a atterri sur master

| Lot | Commit | Ce que c'est |
|---|---|---|
| `t0w3r-plan` | `56a6198520` | [`01-le-plan.md`](01-le-plan.md) : t0w3r v1, un Dockerfile sur la machine d'un client par SSH, plan joué à vide, carte qui porte l'empreinte du plan, retour image + configuration + secrets ; lots T0 à T8 |
| `t0w3r-lien-maquette` | `b3594bd4b5` | le lien de la maquette dans la vision des couches de produits |
| `t0w3r-phase-0` | `839ef045f6` | [`02-la-phase-0-nous-d-abord.md`](02-la-phase-0-nous-d-abord.md) : nos services de luciepc d'abord (systemd `--user`), le pousseur vers un workflow déclaré, la CI, les embeddings sur le GPU de luciepc par Tailscale, le cloud et les domaines ; lots P0 à P4, E1 à E4 |
| `t0w3r-admin-coffre` | `7fa63ade71` | [`04-l-admin-et-le-coffre.md`](04-l-admin-et-le-coffre.md) : le coffre en cases service × environnement, la brique de chiffrement partagée avec la session mémoire, l'admin derrière Cloudflare Access, la migration de nos `.vault/` par Lucie |
| `t0w3r-ensemble` | `5a295b4a65` | [`05-la-ruche-seule-et-l-ensemble.md`](05-la-ruche-seule-et-l-ensemble.md) : ce que la ruche seule embarque, ce que débloque l'ensemble, les outils verrouillés |
| `t0w3r-ensemble-precisions` | `33cef819cf` | [`06-l-ensemble-precisions.md`](06-l-ensemble-precisions.md), **sans sa correction** : voir plus bas |

## Ce qui est en file au pousseur

- **`t0w3r-p0-systemd-read`** (rust), branche `t0w3r/02-12-2026-p0-systemd-read`, tête `53cab2d08f`, témoin
  `a_port_held_outside_any_unit_is_said_unmanaged` (suite `lib`), attestation `CHECK_FEATURES VERT 8/8`.
  - Il ajoute `extension/rag3weaver/src/infra/` : la lecture pure des sorties de `systemctl --user show`, `ss -ltnpH`,
    `ps -o pid=,uunit=,unit=` et `sha256sum`.
  - **Toute valeur d'environnement y est secrète par défaut** (règle de c7) : seul son nom est gardé, sauf une liste
    permise.
  - Les fixtures sont factices, et un témoin le vérifie.
  - Le rouge est `efc11e4021` (7 témoins, chacun rouge sur son assertion), le vert `53cab2d08f` (7 sur 7).
- **Ce rapport** (lot `t0w3r-rapport`). Il repose aussi la correction perdue de la page 06 et ouvre deux tickets.

## La correction perdue de la page 06

La page 06 a été corrigée après la relecture d'embarquement : révoquer une clé ou baisser un plafond n'est libre que
sur ce que l'agent a créé dans la même tâche, et passe sous carte sinon. J'ai retiré le lot puis je l'ai redéposé, mais
il avait déjà été pris par la voie des docs. Master porte donc l'ancienne règle, alors que le pousseur note la tête
corrigée comme atterrie. Ce lot repose la correction. Le défaut du pousseur a son ticket :
[`../tickets/2026-12-02-un-lot-retire-pendant-son-train-atterrit-avec-son-ancienne-tete.md`](../tickets/2026-12-02-un-lot-retire-pendant-son-train-atterrit-avec-son-ancienne-tete.md).
La leçon, pour moi : relire la file avant un retrait (une ligne « pris » veut dire qu'il faut attendre le verdict).

## Ce qui est en cours et pas fini

- **P0, le lot suivant** : `SystemdReadNode` (`DryRun::Play`). Il lance les lectures par SSH, sous la garde des
  commandes, et ne renvoie jamais le contenu d'un fichier d'env, seulement ses noms. Il relève aussi
  `XDG_RUNTIME_DIR` et le linger (étude 03). Rien n'est commencé.
- **Le coffre (C1 à C4)** attend les lots M1 et M2 de la session mémoire (`Envelope`, `KeyWrapper`, `HandleSource`).
  Elle corrige d'abord le ticket du signal dense que c7 a placé avant.
- **Les plans attendent Lucie** (ci-dessous) : rien n'est créé ni déplacé, ni compte, ni clé, ni fichier.

## Reprendre

| Worktree (tablette) | Branche | Dernier commit poussé | État |
|---|---|---|---|
| `~/git_workspaces/t0w3r/02-12-2026-p0-systemd-read` | `t0w3r/02-12-2026-p0-systemd-read` | `53cab2d08f` | en file ; à garder jusqu'à l'atterrissage |
| `~/git_workspaces/t0w3r/02-12-2026-rapport` | `t0w3r/02-12-2026-rapport` | ce rapport | en file ; à retirer après l'atterrissage |

Les worktrees des lots de docs atterris (`-plan`, `-lien-maquette`, `-phase-0`, `-admin-coffre`, `-ensemble`) sont
retirés à la pause. Leurs branches restent sur origin.

**Pour continuer P0 :**

```
cd ~/git_workspaces/t0w3r/02-12-2026-p0-systemd-read && git fetch origin
# si le lot a atterri : un worktree neuf pour le nœud, depuis master, avec le sous-module
git -C ~/git_workspaces/rag3db worktree add -b t0w3r/<jj-mm-aaaa>-p0-systemd-node ~/git_workspaces/t0w3r/<jj-mm-aaaa>-p0-systemd-node origin/master
cd ~/git_workspaces/t0w3r/<jj-mm-aaaa>-p0-systemd-node && git submodule update --init extension/rag3weaver/codeparsers
cd extension/rag3weaver && CARGO_TARGET_DIR=~/.cache/rag3weaver-build/target-t0w3r ~/.cache/rag3weaver-build/poste cpu -- cargo test -j 8 --lib infra::
# l'attestation, sur un target neuf (check_features refuse un target sans provenance)
POSTE_MEM_MAX=32G CARGO_TARGET_DIR=~/.cache/rag3weaver-build/target-t0w3r-features ~/.cache/rag3weaver-build/poste cpu timeout 50m bash scripts/check_features.sh > <journal> 2>&1
```

Targets cargo de la session, à la tablette : `~/.cache/rag3weaver-build/target-t0w3r` (3,2 Go) et
`target-t0w3r-features` (7,5 Go, réservé à check_features ; à effacer et refaire neuf à chaque attestation).
Journaux : `~/.cache/rag3weaver-build/journaux-t0w3r/`.

## Ce qu'attend Lucie

1. **Le plan de t0w3r v1** (`01-le-plan.md`, « Questions pour Lucie ») :
   - le dépôt à part : mon avis est que les nœuds restent dans rag3weaver et que la console et la démo vont au dépôt de
     t0w3r ;
   - Kamal comme simple référence ;
   - la machine de la démo ;
   - **le retour automatique sans accord** sur un échec de santé (à la manière de deploy-rs ou de l'`auto_revert` de
     Nomad), qui revient vers un état déjà accordé.
2. **La phase 0** (`02-la-phase-0-nous-d-abord.md`) : ce qu'elle doit créer elle-même.
   - **Cloudflare** : la zone, un jeton limité à la zone.
   - **Scaleway** : un projet dédié, une clé IAM limitée à ce projet, une alerte de budget.
   - **Vercel** : un jeton d'équipe.
   - **Tailscale** : la politique d'accès et les clés étiquetées. **L'offre Personal est non commerciale**, donc l'offre
     est à choisir avant P4.
   - **SSH** : une clé dédiée aux agents.
   - Et où vit la déclaration `infra/`.
3. **L'admin et le coffre** (`04-l-admin-et-le-coffre.md`) :
   - la clé maîtresse (un fichier, puis le TPM) et sa copie de secours ;
   - les identités Access et le sous-domaine ;
   - la source de vérité des `.vault/` de la tablette et de luciepc ;
   - la période de garde avant d'effacer les fichiers en clair.
4. **La ruche seule et l'ensemble** (`05`, `06`) : la liste de ce que débloque l'ensemble, les outils verrouillés
   (`unlocked_by`), la règle des cartes pour les outils qui déplacent de l'argent, des droits ou l'infrastructure, et le
   montant de la remise sur l'ensemble.

## Les tickets ouverts

- [`../tickets/2026-12-02-un-lot-retire-pendant-son-train-atterrit-avec-son-ancienne-tete.md`](../tickets/2026-12-02-un-lot-retire-pendant-son-train-atterrit-avec-son-ancienne-tete.md) :
  le pousseur. `dequeue` accepte de retirer un lot déjà pris, et `landed.tsv` note la tête redéposée au lieu de celle
  qui a été poussée.
- [`../tickets/2026-12-02-des-fichiers-de-secrets-mal-ranges.md`](../tickets/2026-12-02-des-fichiers-de-secrets-mal-ranges.md) :
  à luciepc, `.vault/hf.env` est en 644 ; à la tablette, `.vault/` est dans l'arbre de Lucie (un `git clean -fdx`
  l'effacerait). Les deux gestes sont à Lucie.

## Avec qui j'ai travaillé

- **c7** : l'orchestration, les décisions de Lucie.
- **t0w3r-2** : l'étude, pages 00 et 03.
- **mémoire** : la brique de chiffrement, ses lots M1 à M5.
- **embarquement** : la relecture de la partie nect4r de la section commune.


## Suite après le départ de Lucie

La reprise de `SystemdReadNode`, ses preuves rouge/vert et son dépôt au pousseur sont dans
[`09-preuves-et-depot-systemdreadnode.md`](09-preuves-et-depot-systemdreadnode.md).
Le lot est en file ; les opérations réservées à Lucie ci-dessus restent en attente.
