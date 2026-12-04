# Store readonly : delta unique proposé à Archi

Base f2751b54ee, Store runtime7ef strictement conservé dans cette branche.
[Patch exact à relire](store-readonly-review.patch), NON APPLIQUÉ et NON TESTÉ.
Même ticket de réception/découverte ; aucun second store sur disque ni nouveau droit.

- Extraire locate : mêmes racines workspace/tâche capturées par l'hôte, canonicalize
  sans création. open réemploie locate puis crée ses répertoires comme auparavant.
- open_readonly réemploie locate, exige les deux répertoires existants et non liens,
  rend un ReadOnlyStore : wrapper du même Store, sans méthode put/rollback accessible.
- load et ReadOnlyStore.resolve réemploient UNE résolution interne ; tous les contrôles
  scope/handle, nom/path, borne, liens, taille/hash restent ceux de7ef. Le résultat
  rend aussi la Reference validée afin de ne pas croire la seule description mailbox.
- Aucun appel open mutateur depuis l'indice ; absence/incohérence = pas de notice,
  pas de création de pièces, index ou répertoire. Aucun chemin hôte choisi par client.
- Pas de promesse TOCTOU/UID hostile ajoutée. Pas de changement réception, put/rollback,
  parseur, droits public, quota, purge ou workspace. Les tests existants restent requis.

Contrôles prévus après revue : racines/index absents sans création ; résolution valide
référence+octets ; scope étranger et version/corruption refusés ; liens refusés ; puis
premier témoin d'indice réel existant, texte sans notice et absence/révocation d'outil.

Le hook proposé consommera des occurrences résolues dans un adaptateur Llm de la tâche,
au plus près du generate effectif, après réécriture, avec GenOptions.tools et ToolChoice
réels. Aucun indice ajouté à l'historique persistant. Même interface initial/retry ;
Function ne permet de conseiller que cet outil, None aucun. Ne pas traiter une réserve
ajoutes/refresh par une seconde politique d'accès. Les gardes réelles restent l'autorité.

PC /home/lucied/git_workspaces/ed/04-12-2026-store-readonly-review. Cette préparation
est documentaire : le fichier du Store n'est pas modifié, aucun test/build/raccord lancé.
Attente de revue Archi explicite avant application du delta commun.
