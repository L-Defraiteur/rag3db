# SSH synthétique sous garde — 4 décembre

## Verdict

Source7b4cfa17f3db8c793945e3f58fdd40ec7e21bdfc :
**1/0/0 natif**, 0,13s, compilation57,93s. Confinement validation-4gd5_hwe
VERT/code0/restes[]/nettoyétrue. Aucun modèle, fetch, index, connexion SSH,
clé ou configuration SSH personnelle. Aucun changement de politique.

Même alias fictif alias-synthetique, HostName192.0.2.77 dans deux copies
identiques d’une configuration test-only. Toujours /usr/bin/ssh -G -F
<configuration synthétique> alias-synthetique : aucun chemin SSH implicite
de Lucie. CanonicalizeHostname no ; ProxyCommand/ProxyJump none ;
IdentityAgent/IdentityFile none ; known-hosts /dev/null.

| Configuration | Shell témoin | Exécuteur gardé | Vrai RunCommandNode |
| --- | --- | --- | --- |
| Dans domaine : home/.ssh/config synthétique | ssh0, HostName192.0.2.77 | identique | identique |
| Copie extérieure au domaine | ssh0, HostName192.0.2.77 | ssh255, Permission denied | ssh255, Permission denied |

Le shell témoin passe par /bin/sh puis le même probe.py, même cwd et HOME.
Il est explicitement SANS confinement, pour vérifier la validité de la configuration.
L’exécuteur direct et le vrai nœud partagent exactement Garde Approbation/accord
de ligne et BacASable. Landlock obligatoire, réseau faux ; aucune racine extérieure
ajoutée, aucun basculement du bac. La commande effective du nœud est python3
probe.py qui lance le vrai ssh -G, pas un résultat SSH doublé.

Le probe conserve ssh_rc dans son JSON ; son code Python reste0 pour transmettre
le diagnostic. **Code0 du wrapper ne signifie pas succès SSH** : ssh_rc255
est conservé, sans expansion, dans le cas extérieur.

## HOME et cause encore inconnue

Source relue : commande.rs::lancer construit Command par argv, hérite
l’environnement de l’hôte, retire wrappers de compilation/SCCACHE puis
superpose bac.env. HOME ne fait pas partie des variables retirées
(variables_du_poste_hors_du_bac). backend_code::build_bac_a_sable construit
bac.env depuis sandbox.env. RunCommandNode transmet ce bac au même exécuteur ;
il ne choisit pas lui-même une configuration SSH. HOME synthétique déclaré
est identique dans les reçus, même quand l’accès extérieur est refusé.

La configuration est sélectionnée ici par -F. La sélection par défaut d’OpenSSH,
son éventuel choix du domicile utilisateur indépendamment de HOME, le chemin
effectivement choisi et ses droits dans l’installation tablette, ainsi que la
résolution du nom final, ne sont PAS mesurés. Aucun appel implicite susceptible
de lire le SSH personnel n’a été joué. Le profil de Lucie n’est pas reproduit.

**L’erreur réelle Could not resolve hostname n’est pas reproduite.**
Ce contrôle distingue une expansion correcte lorsque la configuration est lisible
et un refus d’accès sous confinement. Aucun écart propre à RunCommandNode par
rapport au même exécuteur gardé. Perte d’alias faute de configuration : hypothèse,
pas cause établie ni panne DNS globale démontrée. Binaire tablette inchangé.

## Recette et preuves

Branchecodex/tty-ssh-alias-diagnostic-04dec, worktreePC :
/home/lucied/git_workspaces/tty/04-12-2026-conclusion-isolated.
Basec4b5080f372e275d1b5d58808468c8aa6684de06/produit09cf3c8f9a.
Delta test-only : run_nodes_ssh_alias_tests.rs et sa déclaration cfg(test).
Aucun correctif runtime. Sous-module82df8c08f833fb6fe4a1362dfba7c7288bc7c27f
inchangé/propre. Target hôte de ce même worktree :
/home/lucied/.cache/rag3weaver-build/target-tty-conclusion-isolated-host-r1-04dec.
Target TTY et Cargo.lock privé de l’ancien worktree intacts.

Poste cpu, mémoire32GiB, jobs8, plafond target32GiB.
Deux refus AVANT le natif conservés : r1 bibliothèque sélectionnée par défaut
trop ancienne et poste imprécis ; r2 RAG3DB_LIB reçoit un chemin au lieu du nom
attendu. r3 utilise le nom épinglé2589c50f… et poste cpu, sans exemption,
sans rebâtir le moteur. Ces refus de recette ne prouvent aucun échec SSH.

Preuves privéesPC : /home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-ssh-synthetic
Six reçus shell/exécuteur/run_command, configurations/probe synthétiques,
trois journaux/rc, qualified.json et verdict confinement.
Manifest proof-sha256.txt SHA256 : f52e4243dca96ff0291d23f30e55ebd86d950a5c3416bd42398ffb088238edfc.
Processus terminés, confinement nettoyé ; aucun service laissé ouvert.
Pas de preuve lourde copiée tablette, de F9 ou de passe générale.

## Suite distincte

Rapport réel et tickets expurgés publiés D’ABORD sous
a056ef2c192aa90b155dd56f41585492ca4069cf, branchecodex/tty-multi-repo-preflight-04dec,
rapport10-premier-parcours-reel-multi-depots.md.
Trois conclusions = trois runs/step_done après un fetch unique ; rattachement
distinct au ticket TTY existant. Aucun correctif de rendu ou clôture ici.

Ticket multi-dépôts ouvert, SHA distant non établi. Aucun nouveau fetch/modèle,
accès aux clés ou élargissement de racines autorisé par ce contrôle.
