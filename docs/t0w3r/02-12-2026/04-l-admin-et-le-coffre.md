# L'admin et le coffre : le plan court

2 décembre 2026, session t0w3r-main, à la demande de Lucie (par c7) : **une partie admin pour nous, avec un coffre de
secrets à la manière d'Infisical, qui deviendra ensuite une fonction de t0w3r vendue aux clients.** Même chemin que la
phase 0 ([`02-la-phase-0-nous-d-abord.md`](02-la-phase-0-nous-d-abord.md)) : nous d'abord. Les règles viennent de la
vision `extension/rag3weaver/visions/2026-11-30-les-couches-de-produits-et-les-formules.md` (« Les secrets, à la
manière d'Infisical »), et les outils établis de [`00-l-etude.md`](00-l-etude.md) (Infisical, Doppler) et de
[`03-l-etude-de-la-phase-0.md`](03-l-etude-de-la-phase-0.md) (Cloudflare Access).

**Rien n'est créé ni déplacé avant que Lucie valide ce plan.** Aucun agent ne lit une valeur de secret, ni pour ce
plan, ni pour la migration : le relevé ci-dessous ne porte que des noms de fichiers et leurs droits.

## 1. Le coffre

**Le rangement, au cœur du modèle : des cases service × environnement, comme Infisical** (Lucie, 2 décembre).

- Chaque **service** (un projet : `pusher`, `host`, `embeddings`, `nect4r`, `site`…) a ses **environnements** (`dev`,
  `demo`, `prod`, et d'autres déclarés).
- Un secret vit dans **une case service × environnement**, avec des dossiers à l'intérieur si besoin. Un même nom a
  donc une valeur par environnement.
- Chaque secret a des **versions** immuables, avec leur auteur, leur date et leur raison. On revient à une version
  précédente comme on revient sur un déploiement. Un secret peut être une valeur ou un fichier (le JSON d'un compte de
  service).
- **La comparaison des environnements d'un service se voit d'un coup d'œil** : un tableau des noms par environnement,
  avec ce qui manque en `prod` mais existe en `dev`. Il ne montre que les noms, les versions et `last4`.
- **Un accès se donne sur une case précise** (une personne, un agent ou un hôte, sur `pusher × prod`), jamais sur tout
  le coffre.
- **Une injection se fait pour un environnement nommé.**

**Ce rangement sert à stocker et à retrouver, rien de plus** (précision de Lucie). La logique d'usage reste libre
au-dessus, dans l'applicatif de t0w3r et dans les déclarations : quels secrets un déploiement reçoit et comment, les
règles, les combinaisons, les héritages (« `demo` reprend `prod` sauf ce qu'il surcharge »). Le modèle de stockage ne
fige aucune de ces règles. Elles se déclarent, se jouent à vide et se montrent dans le plan, comme le reste.

**Le chiffrement par enveloppe.**

- Une **clé maîtresse**, hors du dépôt et hors de la base, chiffre des **clés de données**, une par case service ×
  environnement. Les clés de données chiffrent les valeurs.
- Chaque valeur est chiffrée par un chiffrement authentifié (AEAD). Les données associées portent l'adresse et la
  version (`service/env/dossier/NOM@v`) : un chiffré recopié sous une autre adresse ne s'ouvre pas.
- Tourner la clé maîtresse revient à rechiffrer les seules clés de données. Tourner une clé de données rechiffre ses
  valeurs, par lots.
- **Une seule brique de chiffrement**, partagée avec les champs `Secret` chiffrés que prépare la session mémoire
  dans rag3weaver (voir « La brique commune »). Le coffre y ajoute l'enveloppe, les versions, les poignées et
  l'audit.

**La clé maîtresse.**

- **Pour nous** : un fichier en lecture seule pour son propriétaire, à luciepc, hors de tout arbre git (par exemple
  `~/.config/rag3weaver/coffre/`). Elle est lue par le seul hôte du coffre, au démarrage.
- **Ensuite** : scellée par le TPM de la machine (`systemd-creds encrypt --with-key=tpm2`, déchiffrée par systemd au
  lancement de l'unité), pour qu'une copie du disque ne suffise pas.
- **Pour le produit** : un KMS (celui de Scaleway, celui de Google), ou la clé du client chez lui.
- **Sa perte est la perte du coffre.** Une copie de secours, hors ligne, est tenue par Lucie, et c'est elle qui
  choisit où.

**Les poignées.** Un agent ne manipule que `secret://<service>/<env>/<dossier…>/<NOM>[@version]`, avec au plus
`last4`, la version et la date. Ce qui lui est offert :

- lister les noms, les versions, les dates et les échéances, **jamais une valeur** ;
- **injecter** une poignée dans une commande, comme variable d'environnement du processus enfant, par la garde
  (`Commande`, `RunCommandNode`) ; ou au déploiement, comme fichier d'environnement distant, en `0600` ;
- **proposer** de créer, de tourner ou de retirer un secret, toujours par une carte d'accord. La valeur est saisie
  par la personne dans un champ à part de l'admin, jamais dans la conversation.

**La règle de fuite**, de la vision, appliquée à toute sortie d'une commande ou d'un déploiement qui a reçu une
poignée, avant que l'agent la voie :

- sont masqués la valeur entière, ses formes encodées (base64, base64url, URL, hexadécimal), et **tout passage d'au
  moins `k = min(12, moitié de la longueur)` caractères consécutifs du secret**, où qu'ils soient dans le secret ;
- un secret très court n'est masqué qu'en entier, et les motifs connus de clés d'API (déjà déclarés dans
  `templates/secrets/patterns.json`) le restent aussi ;
- l'hôte découpe chaque secret injecté en fenêtres de `k` caractères et les cherche toutes d'un coup dans la sortie
  (un automate d'Aho-Corasick) ;
- les quatre derniers caractères seuls passent (« ••••7f3a ») ;
- une fuite masquée est dite à l'agent (« un secret a été masqué dans cette sortie ») et notée dans l'audit ;
- les seuils sont dans une table déclarée.

Le masque par motifs qui existe (`src/script/secrets.rs`) devient un cas de cette règle.

**L'audit.** Un journal en ajout seul. Il note chaque lecture, qu'elle soit injectée ou révélée à une personne,
chaque changement et chaque fuite masquée :

- qui : la personne, ou l'agent avec sa session, sa tâche et son pas ;
- quelle poignée et quelle version ;
- pour quoi (l'identifiant de la commande ou du déploiement) ;
- l'heure de l'événement ;
- le résultat.

Il ne contient jamais une valeur. Il est cherchable, comme le registre des dépenses.

**Les accès, case par case.** Une table déclarée dit qui peut utiliser quelle case, et pour quoi faire :

- « l'hôte du `pusher` injecte `pusher × prod` au démarrage » ;
- « un agent de rôle `ops` injecte `host × demo` dans une commande accordée » ;
- « seule Lucie révèle une valeur, depuis l'admin, après une nouvelle authentification ».

Ce qui n'est pas permis est refusé, dit et audité.

**La rotation.** Une échéance est déclarée par secret (90 jours, avec un chevauchement). Le coffre rappelle l'échéance
par une carte : par les rendez-vous déclarés quand ils existeront, d'ici là à l'ouverture de l'admin. Pour nos
fournisseurs, c'est Lucie qui crée la nouvelle clé dans leur console. La rotation automatique ne viendra que là où
l'API du fournisseur le permet, et plus tard.

**Où il vit.** Le coffre est le backend d'un hôte rag3weaver dédié, avec sa propre base, à part de l'état partagé de
la vision et de l'hôte de travail.

## La brique commune avec la session mémoire (accordée le 2 décembre)

La session mémoire conçoit les champs `secret` chiffrés de rag3weaver. Sa page de conception viendra sous
`docs/memoire/`, avec son lot 1. Nous partageons une seule brique :

- **XChaCha20-Poly1305**, de la crate `chacha20poly1305` de RustCrypto (Apache-2.0 ou MIT). `ring` est écarté, sa
  licence sort du cadre. Le nonce est aléatoire et fait 24 octets. Les données associées sont l'adresse de la valeur.
  Les clés de données sont tirées au hasard (getrandom), sans dérivation.
- **Deux couches séparées** :
  - sceller une valeur sous une clé de données donnée (`Envelope::seal(plaintext, aad, dek)` et `open`) ;
  - envelopper une clé de données sous la maîtresse (le trait `KeyWrapper { key_id, wrap, unwrap }`). Sa première
    réalisation est un fichier (`RAG3WEAVER_MASTER_KEY_FILE` : 32 octets, en `0600` exigé, refusé dans un dépôt git) ;
    le TPM ou un KMS en ajouteront d'autres, sans toucher au reste.
- **Sans clé, un champ secret refuse d'écrire**, en le disant. Il ne retombe jamais sur le clair.
- **En clair restent** `key_id` (une empreinte de la clé maîtresse), la version, la date et `last4`. Jamais une
  empreinte simple du secret. Pour reconnaître une valeur sans la déchiffrer, la brique offre un HMAC sous une clé
  dérivée de la maîtresse.
- **La rotation de la clé maîtresse** rechiffre les seules clés de données enveloppées, par lots et avec reprise.
- **Dans la brique aussi**, pour ne pas les faire deux fois : la résolution d'une poignée par l'hôte, au dernier
  moment, dans le processus, pour un outil qui déclare l'accepter ; et la relecture des retours par fenêtres (la règle
  de fuite ci-dessus).

Les champs `secret` des entités prennent une clé de données par valeur. Le coffre prend la sienne par case
service × environnement et se branche sur la brique comme une **source de poignées**. Il ajoute au-dessus les cases et
leurs dossiers, les versions, la comparaison des environnements, les accès par case, l'injection et l'audit des
usages.

## 2. La partie admin, réservée à nous

**Ce qu'elle montre**, d'après ce que nous avons :

| Page | Ce qu'elle montre | D'où |
|---|---|---|
| Services | ce qui tourne à luciepc, le plan joué à vide, l'historique, le retour | phase 0 (P0 à P3) |
| Coffre | services et environnements en cases, la comparaison des environnements, noms et versions, échéances, audit ; la saisie d'une valeur par Lucie | ce plan |
| Clés et jetons | nos accès chez les fournisseurs (Cloudflare, Google : Vertex et `luciform-mail`, Anthropic, Hugging Face, npm) : fournisseur, portée, échéance, où il sert ; des entrées du coffre avec leurs métadonnées | ce plan |
| Tenants de nect4r | les tenants, leurs clés (noms seulement), leurs plafonds | l'API de nect4r, à accorder avec nect4r-main |
| Hôtes de démo | les hôtes, leur sous-domaine, leur plafond (10 $ par jour) | phase 0, P3 |
| Dépenses du jour | le registre des dépenses, les plafonds d'essai et de démo | `usage_ledger`, `/ide/prices` |

**Comment elle est servie.**

- Par un hôte rag3weaver « admin » à luciepc, sur 127.0.0.1, dans une section de l'IDE (React) que seul cet hôte
  sert.
- De l'extérieur, par un tunnel Cloudflare vers un sous-domaine de `luciformresearch.com`, **Cloudflare Access
  devant** (seules les identités de Lucie).
- **L'hôte vérifie lui-même l'en-tête `Cf-Access-Jwt-Assertion`** : la signature, contre les certificats de l'équipe
  Access, l'audience et l'échéance. Sans cette vérification, Access ne protège rien (`03-l-etude-de-la-phase-0.md`).
  Une requête sans jeton valide est refusée, même venue du tunnel.
- Révéler une valeur demande une authentification récente.

## 3. La migration de nos fichiers dans le coffre

**Le relevé, des noms seulement** (2 décembre) :

| Où | Fichiers secrets | Droits | Remarques |
|---|---|---|---|
| tablette, `~/git_workspaces/rag3db/.vault/` | `anthropic.env`, `hf.env`, `npm.env`, `vertex-sa.json` | `600` | dans l'arbre de Lucie, ignoré par git : un `git clean -fdx` dans son arbre l'effacerait |
| tablette, `~` | `cloudflare-t0w3r.env` | `600` | — |
| luciepc, `~/git_workspaces/rag3db/.vault/` | `hf.env`, `vertex-sa.json` | **`644` pour `hf.env`**, `600` pour l'autre | `hf.env` est lisible par tous les utilisateurs de la machine : à repasser en `600`, par Lucie |
| luciepc, drop-in `rag3weaver-pusher.service.d/vertex.conf` | désigne `vertex-sa.json` par son chemin | — | un consommateur à basculer |

Les autres fichiers de `.vault/` (des scripts, des notes, `forks`, `pont-navigateur`) ne sont pas des secrets au sens du
coffre. Lucie dira ce qu'ils sont.

**La marche, sans que personne d'autre que Lucie ne voie une valeur :**

1. **Le coffre existe, vide.** Lucie crée la clé maîtresse par une commande qu'elle lance elle-même (`! … coffre
   init`). La commande écrit la clé en lecture seule et ne l'affiche jamais. Elle range la copie de secours.
2. **L'import, fichier par fichier, par Lucie.** L'agent prépare la commande et Lucie la lance avec `!`. La commande
   lit le fichier sur place, écrit une version chiffrée dans la case choisie (par exemple `embeddings × prod`), et
   n'affiche que le nom, la version, `last4` et le HMAC de la brique (jamais un sha256 nu, qui trahirait une valeur
   courte). La valeur ne passe ni par la
   conversation ni par un agent.
3. **Les consommateurs basculent un par un, chacun par un plan de la phase 0 et une carte.** Exemple : le pousseur.
   Son drop-in `vertex.conf` ne désigne plus un fichier de `.vault/`. Au démarrage, le coffre dépose le fichier
   dans un dossier en mémoire (`/run/user/<uid>/…`, `0600`), et l'unité le lit. Le témoin du pousseur et sa sonde
   le confirment, et le retour vers l'ancienne façon de faire reste à un geste.
4. **Les fichiers en clair ne s'effacent qu'à la fin.** Quand plus rien ne les lit (le relevé de la phase 0 le
   montre), Lucie les efface elle-même, après une période de garde qu'elle fixe. D'ici là, chaque fichier existe deux
   fois, et la page « Clés et jetons » le dit.

**Ce qui reste hors du coffre :**

- la clé maîtresse et sa copie de secours ;
- les identifiants dont le coffre a besoin pour démarrer et être joint : le fichier du tunnel Cloudflare de l'hôte
  admin, l'état de Tailscale ;
- les clés SSH des machines (dans `~/.ssh`, pour l'instant) ;
- tout ce dont la panne du coffre empêcherait la réparation.

## 4. Ce qui deviendra le produit, et ce qui reste à nous

| Dans t0w3r, vendu | À nous seulement |
|---|---|
| le coffre multi-tenant, rangé en cases service × environnement pour chaque client, **la clé maîtresse du client** (son KMS, ou gardée chez lui), et nous ne lisons jamais ses valeurs | l'inventaire de nos accès chez les fournisseurs |
| les poignées, l'injection au déploiement, le masque par fenêtres, l'audit, les portées, la rotation déclarée | la vue des tenants de nect4r et de nos hôtes de démo |
| le pont vers un coffre que le client a déjà (Vault, Infisical, Doppler, par leur API) | nos budgets et nos dépenses du jour |
| les pages Services, Coffre et Historique de l'admin, qui deviennent la console de t0w3r | la vue d'opérateur sur tous les tenants (le support), sans aucune valeur |

## Les lots

Chaque lot a ses témoins, vus rouges avant le correctif. Le code vit dans rag3weaver sous un nom générique (le coffre
sous `src/vault/`, la brique où la mémoire la pose), jamais sous le nom d'un produit. La logique d'usage (quels secrets
un déploiement reçoit, les héritages) n'y est pas : elle appartient aux déclarations et à t0w3r.

| Lot | Ce qu'il livre | Témoins |
|---|---|---|
| **M1 à M5** la brique (session mémoire) | M1 `Envelope`, `KeyWrapper` par fichier, le type `secret` et son refus sans clé ; M2 la poignée et sa résolution par l'hôte ; M3 la relecture des retours par fenêtres ; M4 la rotation ; M5 les versions et l'audit | ceux de la mémoire, dont la règle des fenêtres : un passage de `k` caractères pris n'importe où, les formes encodées, les quatre derniers qui passent, un secret court masqué seulement en entier |
| **C1** les cases | services, environnements déclarés, dossiers ; une clé de données par case, enveloppée par la brique ; versions ; valeurs et fichiers | `a_name_has_one_value_per_environment`, `a_ciphertext_copied_to_another_case_does_not_open`, `the_master_key_is_never_written_to_the_base` |
| **C2** la comparaison | le tableau des noms par environnement d'un service, sans valeur | `the_comparison_shows_what_prod_lacks_and_no_value` |
| **C3** les accès et l'injection | accès sur une case précise ; le coffre comme source de poignées de la brique ; injection pour un environnement nommé, dans une commande par la garde ou dans un fichier d'env distant | `an_access_on_one_case_opens_no_other`, `a_handle_is_injected_for_its_named_environment_without_reaching_the_agent` |
| **C4** l'audit des usages | dans le format d'audit de la brique (M5), plus la case et le but | `each_use_leaves_an_audit_line_without_the_value`, `a_refused_access_is_said_and_audited` |
| **C5** l'hôte admin derrière Access | vérification de `Cf-Access-Jwt-Assertion` par l'hôte | `a_request_without_a_valid_access_token_is_refused`, `a_token_for_another_audience_is_refused` |
| **C6** les pages admin | Services, Coffre, Clés et jetons, Tenants, Démos, Dépenses | témoins de routes, puis le parcours essayé |
| **C7** la migration | les commandes `init` et `import` lancées par Lucie, puis la bascule des consommateurs un par un | `import_prints_names_and_fingerprints_only`, puis chaque bascule par son plan |
| **C8** la rotation | échéances déclarées, rappel par carte | `a_due_secret_opens_its_card` |

**L'ordre.** M1 et M2 de la mémoire d'abord, puis C1 à C4 au-dessus, M3 à M5 avançant à côté : le coffre est utile sans interface, par les commandes et
le MCP. Viennent ensuite C5 et C6 (l'admin), puis C7 (la migration, au rythme de Lucie) et C8. P1 et P2 de la phase 0
avancent à côté : la bascule d'un consommateur (C7) est un plan de la phase 0.

## Questions pour Lucie

1. **La clé maîtresse** : un fichier à luciepc d'abord, puis le TPM ? Où ranger la copie de secours ?
2. **Access** : quelles identités Google ? Quel sous-domaine pour l'admin ?
3. **La source de vérité des fichiers de `.vault/`** : ceux de la tablette ou ceux de luciepc, quand ils diffèrent ?
   Les deux `hf.env` et les deux `vertex-sa.json` sont-ils les mêmes ? Je ne le vérifie pas, puisque je ne lis pas
   les valeurs. C'est le premier import qui le dira, par les empreintes.
4. **La période de garde** avant d'effacer les fichiers en clair.
5. **`hf.env` en `644` à luciepc** : à repasser en `600` dès maintenant (`chmod 600`), par elle.
