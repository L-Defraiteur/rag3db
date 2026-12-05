# Les contrats des outils de l’équipier sont en Rust

- **État** : ouvert
- **Famille** : produit
- **Gravité** : changer la présentation des outils exige un nouveau binaire.
- **Atteignable en service** : oui, catalogue du pas d’équipe.
- **Touche rag3weaver** : oui, gabarits et hôte.
- **Pour** : orchestration ; ED pour les consignes système, Archi pour le contexte projet sur leurs branches.
- **Signalé par** : Lucie le 5 décembre 2026.

Déplacer les définitions natives proposées au modèle (nom, description, paramètres) dans un gabarit commun. Garder la sélection effective, les opérations et les contrôles dans l’hôte. Vérifier sur le vrai catalogue du pas qu’une description personnelle arrive au modèle sans reconstruire et qu’un outil indisponible reste absent. Aucun appel fournisseur.

## Résultat de la passe du 5 décembre

Le changement produit `7d1eeea75b` place les douze définitions (descriptions de l’outil et des paramètres, schémas complets) dans `templates/teammate/prompts/tools.json` de rag3weaver. Le fichier personnel homonyme est relu à chaque pas. Une surcharge peut changer les descriptions en conservant la forme du contrat. Le choix des outils proposés, leurs opérations et les contrôles d’accès restent ceux de l’hôte. Le ticket reste ouvert jusqu’à intégration.

Même témoin de conversation sur hôte jetable, avec modèle local scripté. Avant le changement, `report` arrivait au modèle avec le texte Rust malgré le gabarit personnel (0/1/0, validation-555_tvb_). Après le changement, le modèle reçoit le texte personnel et la description modifiée de `text`, voit toujours `edit_plan` et ne voit ni `browser_tabs` ni `send_to_session` (1/0/0, 0,98 s, validation-qyqogdbu, aucun reste). Aucun appel fournisseur. Sur luciepc, journaux dans `~/.cache/rag3weaver-build/orchestration-gabarits-outils-05dec/{red,green}.log`.

## Banc — juge de contenu, prise du 5 décembre

Porteur Banc sur `codex/banc-content-decision-05dec`, WT PC `/home/lucied/git_workspaces/banc/05-12-2026-content-decision`, base f6c9460d7c. Périmètre réservé : bloc judge_the_content/CONTENT_QUESTION, module de décision neuf, graphe et prompt content_judge ; aucun tool_defs/projet/prompt système. Composer GraphTool/RhaiNode et user_prompt existants, pas de moteur supplémentaire. Même éligibilité livrée (pas de texte, request sans expects, rapports présents et chacun <300 caractères). Modèle, sélection, limites, coût et parsing du verdict restent runtime. Témoin local discriminant : modifier question puis éligibilité dans le même hôte/binaire ; invalidité refuse avant appel. Aucun fournisseur, matrice ou dépôt.

### Banc — source qualifiée

`ede453fed072e703a2f1baa88524d1c35800377d` / `codex/banc-content-decision-05dec` : éligibilité GraphTool/RhaiNode dans content_judge.mmd et question dans prompts/content_judge.md, chargées à chaque décision. Modèle, bornes512/0/Minimal, compteur et interprétation restent runtime ; aucun deuxième moteur. Rouge causal question ignorée4332, rouge de préparation (description obligatoire du graphe témoin) diagnostiqué06b8, final1/0/0 dans même hôte/binaire +4contrôles existants verdict/coût/incertitude verts. Rapport `docs/banc/05-12-2026/01-juge-de-contenu-declare.md`, preuves PC `~/.cache/rag3weaver-build/banc-content-decision-final-20261205`. Aucun fournisseur/F9/global/dépôt ; migration coordonnée encore ouverte. Pas de modification tool_defs/projet/système des autres porteurs.
