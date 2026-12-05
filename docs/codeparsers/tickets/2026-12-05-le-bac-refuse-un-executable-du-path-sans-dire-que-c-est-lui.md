# Le bac refuse un exécutable du PATH sans dire que c'est lui

- **État** : ouvert le 5 décembre 2026.
- **Famille** : produit
- **Gravité** : l'agent lit une erreur système nue et perd un essai. Sur une machine dont les outils passent par des
  shims (fnm, nvm, asdf, pyenv…), il peut aussi ne jamais trouver l'exécutable qu'il cherche.
- **Atteignable en service** : oui, tout `run_command` d'un équipier sous la porte `bac`.
- **Touche rag3weaver** : oui, `run_command` et son bac.
- **Pour** : codeparsers ; attribué par l'orchestration le 5 décembre.
- **Signalé par** : banc, passe réelle « catalogue » du témoin 1, 5 décembre 2026
  (`docs/banc/05-12-2026/03-passe-reelle-catalogue-du-temoin-1.md`).

## Le constat

L'agent (`gpt-6.2-sol`) lance `python3 generer_catalogue.py && node -e '…'`. Le script Python passe. `node` se résout,
par le PATH de la personne, vers le shim fnm `~/.local/state/fnm_multishells/<id>/bin/node`, et la commande finit ainsi :

    code 126
    sh: ligne 1: /home/lucied/.local/state/fnm_multishells/2854089_1796471724501/bin/node: Permission non accordée

L'agent dit « faute d'accès à l'exécutable Node configuré », lance `/usr/bin/node --version` (v26.13.1), puis rejoue
son test avec `/usr/bin/node`, qui passe. Trace : `~/.cache/rag3weaver-build/banc-passe-reelle-magasin-catalogue-20261205-1313/trace.json`
à luciepc, run `agent-1a246210461-8`.

## Les deux défauts

1. **Le plus important : le refus ne dit pas que c'est le bac.** L'agent lit une erreur système nue. Il doit lire, par
   exemple : « refusé par le bac : `…/fnm_multishells/…/bin/node` est hors des racines permises ; essaie
   `/usr/bin/node` » (l'exécutable du même nom trouvé dans une racine permise, s'il y en a un). Il faut reconnaître un
   126, ou un `EACCES` sur un exécutable situé hors des racines du bac, et le dire avec le chemin et l'alternative.
2. **À décider : le bac refuse un exécutable que le PATH de la personne désigne.** Deux voies :
   - élargir les racines permises aux dossiers d'outils de la personne que le PATH nomme (en lecture et exécution
     seulement) ;
   - ou résoudre le shim vers le vrai binaire qu'il désigne, et ne permettre que celui-ci.

## Comment le vérifier

Un témoin sur faux modèle, sous la porte `bac`. Un PATH dont le premier `node` est un exécutable hors des racines
permises, un `run_command` qui l'appelle, et le résultat que lit l'agent : il nomme le bac, le chemin refusé et
l'exécutable permis du même nom. Pour la seconde voie, le même `run_command` passe.
