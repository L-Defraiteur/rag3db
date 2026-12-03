# Basculer le travail sur luciepc et libérer la tablette

- **État** : fait le 3 décembre 2026
- **Famille** : exploitation
- **Gravité** : ralentissements et manque de place sur le poste de Lucie
- **Atteignable en service** : oui, sur le poste de développement
- **Touche rag3weaver** : oui, worktrees, index d’essai, caches de compilation et coordination
- **Pour** : orchestration
- **Signalé par** : Lucie
- **Ouvert le** : 3 décembre 2026

Le travail de projet reprend sur luciepc. Le minuteur de coordination y est actif et activé. Celui de lucie-tablette est inactif et désactivé. Le premier tour sur PC est terminé et sa passation publiée sur la branche de reprise. Banc a confirmé le worktree PC et la tête publiée 586157f0e2. Archi, ED, TTY, Recherche et Codeparsers ont également identifié leur point de reprise.

Sur la tablette, 73 worktrees de lots intégrés ont été retirés après contrôle de la branche distante, de l’état Git, des fichiers ignorés, des sous-modules et de l’utilisation locale. Git a conservé un autre arbre contenant un sous-module. Sur confirmation explicite de Lucie, les neuf mesures du 24 novembre (a à i), leurs index, leurs copies de tâche et leurs worktrees ont été retirés. Les neuf commits de mesure sont conservés dans un bundle vérifié sur PC. Le dépôt principal compte désormais 271 worktrees enregistrés, contre 353 au départ. Les arbres auxiliaires des tâches appartenaient à des dépôts de configuration distincts.

Les sorties Cargo de six targets locaux ont été nettoyées. Trente-six dossiers de preuves et un modèle de banc ont une copie vérifiée sur PC. Huit autres copies d’index de test ont été transférées avec leurs fichiers associés et comparées par somme de contrôle avant retrait local. Le dépôt de Lucie, ses films et les bases ouvertes de son hôte sont préservés.

Espace libre mesuré sur la tablette : 97 Gio au départ, 188 Gio au contrôle final. Au même moment, luciepc dispose de 280 Gio. Les blocs partagés du système de fichiers empêchent d’additionner les tailles de répertoires pour retrouver le gain réel.

Les inventaires, relevés de retrait, archives d’index et le bundle sont sur luciepc dans `~/.local/state/rag3db-migration/2026-12-03/`. Le fichier `worktrees.jsonl` donne les chemins, branches et commits avant nettoyage. La liste des retraits permet de reconstituer un worktree sans changer l’arbre principal.
