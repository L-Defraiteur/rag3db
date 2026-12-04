# Formats joints et refus utile de lecture textuelle — contrat préparé

Même [ticket de découverte](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md),
pas de ticket doublon. Priorité Lucie du 4 décembre : **format de pièce reconnu et
retour contextuel de read_file seulement**. Recherche selon le but, classement de
capacités et comparaison de prompts reportés, sans dépendance créée. Le lot visiteur
et son vérificateur restent chez Banc, sans changement ni rejeu.

## Existant recoupé, pas nouvelle garantie

Source relue bad60a46b5 (hérite a797/9050), master distant d5beef3300 ; les ajouts
backend_templates de cette chaîne sont des sources qualifiées distinctes, pas un pin
master affirmé. Toujours lire le catalogue effectivement offert au profil concerné.

- `daemon_host/teammate_tools.rs` : backend_templates liste et filtre littéralement
  noms/manifeste/README de la source réellement utilisée par create_backend. Pas FTS
  ni classement sémantique du catalogue. Son nom et son schéma ne sont utilisables
  dans un indice que si le catalogue final les expose.
- `tool_outputs.rs` : OutputSearch/HybridOutputSearch classe des sources déjà
  résolues dans l'OutputKeep du demandeur. Ce n'est pas une autorité de catalogue ni
  une preuve qu'un lecteur est appelable. Aucun réemploi de moteur nécessaire ici.
- `agent.rs` rafraîchit les ToolDef avant chaque génération. `agent_adapters.rs`
  applique déjà omission/liste vide/rôle/intersection. Un indice ne peut pas employer
  le catalogue brut avant ces filtres ou survivre à sa révocation.
- `daemon_host/teammate.rs` prépare le contexte du pas et les nouvelles requêtes ;
  `turn_start.rs` monte un graphe déclaré pour mémoire/scout. Ce dernier peut appeler
  un modèle et n'est pas à déclencher pour reconnaître un format. Aucun nouvel appel
  automatique, aucun fournisseur, ni détournement de ce scout pour ce lot.
- `code_tools.rs` : WorkingTree::read utilise from_utf8_lossy ; ReadFileNode dans
  `dataflow/code_nodes.rs` appelle read_file_with, ou read_file_raw pour brut.
  Le FileTools de secours de `teammate_tools.rs` utilise read_to_string et refuse
  le non-UTF8. Il faut couvrir ces deux parcours sans deux règles de suggestion.
- `docparsers/src/lib.rs` : read_workbook choisit le parseur par extension, puis
  celui-ci lit le classeur. Cela ne fournit pas, à soi seul, un contrat de détection
  bornée du format avant lecture. Ne pas confondre extension, ZIP et classeur vérifié.

## Deux déclencheurs indépendants

1. À l'arrivée d'une pièce : après la garde d'accès, vérifier son format depuis la
   source autorisée. Un XLSX vérifié permet un indice court, une fois pour cette
   occurrence/version ; les octets et les cellules ne sont pas injectés dans le contexte.
2. À read_file en mode texte : si ce même format vérifié rend le texte brut inadapté,
   garder un refus intelligible : classeur structuré, pas un document texte ; proposer
   uniquement l'action encore offerte à cet instant. Aucun dump ZIP/texte lossy.

L'action suivante est issue du catalogue courant : lecteur direct réellement exposé,
avec son schéma et son backend autorisé ; sinon appel public de découverte réellement
exposé, par exemple backend_templates avec query="classeur" si son contrat le permet
et si le terme est sourcé dans la documentation livrée. Une capacité de gabarit n'est
pas annoncée comme un outil déjà appelable. Sans lecteur ni découverte autorisés,
nommer la limite, sans nom interdit, chemin interne ou recette de création cachée.
Aucun appel n'est effectué par l'indice ; le modèle garde son choix.

La reconnaissance doit être bornée et distinguer un véritable conteneur OOXML de
la seule signature ZIP. Une extension trompeuse, un ZIP d'un autre type, une archive
corrompue ou une source qui ne donne pas les octets restent inconnus/non vérifiés :
aucune promesse XLSX. Pas d'accès disque de secours derrière une FileSource distante.
La politique de racine s'applique AVANT lecture des octets et détection.

Les textes/CSV gardent leur lecture normale. `format=brut` préserve strictement son
contrat existant de texte exact : ce lot n'invente pas un droit aux octets binaires.
Le comportement si un accès brut binaire est offert ailleurs doit être explicitement
couvert sans le supprimer ni le créer ici. Après création du backend, recomposer
l'action depuis le nouveau catalogue, son paramètre backend et sa propriété réelle ;
ni ancienne suggestion figée ni nom d'outil fantôme.

## Propriété à recouper avant diff runtime

ED garde la façade du pas et la cohérence catalogue/action. Demande à relayer par C7 :
confirmer avec CP le propriétaire de `code_tools.rs`/ReadFileNode et avec le propriétaire
documents celui de la reconnaissance des octets ; confirmer le raccord d'arrivée des
pièces jointes dans la tâche (Archi/runtime) avant toute édition de ces points.
Les derniers états lus d'Archi ne signalent que le lot quota figé, ce qui ne constitue
pas une réservation positive des autres fichiers. Aucun verrou acquis par déduction.
Pas de diff runtime dans cette préparation et pas de seconde implémentation en parallèle.
La primitive manquante éventuelle est une reconnaissance de format sourcée/bornée
commune aux deux déclencheurs, pas un moteur de recommandation général.

## Témoins préparés, non joués

[Cas structurés](format-hints-cases.json) : arrivée et lecture testées séparément,
lecteur direct, découverte seule, aucune action, rôle restrictif, inconnu, extension
trompeuse, autre ZIP, corruption ; puis texte/CSV, brut explicite, création/retrait/
collision de catalogue, hors racine et source sans octets. Ces spécifications ne
prétendent pas être des tests produit ni un rouge acquis.

Après accord de propriété, publier les vrais témoins avant correction : pièces
jetables réelles, vrai point d'entrée de réception/read_file et MockLlm local qui
capture exactement le contexte et les ToolDef, sans fournisseur. La fixture ZIP et
le texte ont des identités distinctes ; vérifier absence d'octets ZIP et d'appels
automatiques, garde refusée avant détection, action conforme au schéma offert.
Sur la source avant correction, attendre un échec d'assertion de contrat, pas une
compilation ; arrêter au premier rouge et diagnostiquer avant la correction.

Mesure bornée à ces deux déclencheurs : sauvegarder contexte avant/après, octets UTF8
et nombre de caractères ajoutés, outils réellement offerts et appels effectués.
Fixer dans la recette une enveloppe courte avant exécution (proposition à discuter :
512caractères d'indice hors chemin, une action au maximum, aucun schéma injecté).
Pour les tokens : tokenizer/modèle nommé et versionné, sinon inconnu ; pas octets/4
présenté comme mesure réelle. Compter les tentatives read_file répétées jusqu'à la
première lecture structurée utile dans le scénario SCRIPTÉ, sans modèle payant.
Ces mesures établissent visibilité et coût mécanique ; pas adoption spontanée ni
réduction réelle des détours d'un modèle. Aucune comparaison de prompts dans ce lot.

## Reprise

PC : /home/lucied/git_workspaces/ed/04-12-2026-format-hints-contract.
Contrat et cas seulement ; aucun runtime, service, test lourd, modèle, droits, UI,
file de dépôt ou sonde Banc modifiés. Le développement attend le recoupement de
propriété ci-dessus, pas une nouvelle dépendance du lot visiteur.

## Destination précisée par Lucie : fichier du workspace de la tâche

La pièce jointe reçue est un fichier du workspace de la tâche. La réception et la
conservation des octets ne dépendent ni d'un parseur disponible ni de la création
d'un backend. L'agent choisit ensuite son usage autorisé : lecture, copie, import
éventuel dans un backend, ou autre traitement offert. L'indice de format ne doit
présenter ni l'import ni create_backend comme préalable ou usage obligatoire.

La référence de source du contrat local doit donc désigner ce fichier autorisé et
sa version dans la tâche. Un backend est une destination ultérieure facultative,
pas l'identité de la pièce reçue. Si aucun lecteur direct n'est offert, la découverte
de capacités reste une possibilité exposée par le catalogue, pas une condition pour
recevoir ou copier le fichier. Cette clarification ne livre aucun raccord runtime
et ne transforme pas les rouges de réception ou d'indice en verts.
