# Découvrabilité publique et juge de normalisation : contrôles gratuits

Suite du [premier réel](15-premier-essai-reel-concession.md), aucun nouveau payé.
Ticket porteur : [juge concession](../tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md).

## Trois niveaux à ne pas confondre

1. Plateforme : ce qu'un outil permet réellement dans l'hôte/politique courants.
2. Indices visibles : descriptions, schémas, chemins et documents offerts au modèle.
3. Agent : ce qu'il a effectivement recherché, lu, conçu et utilisé sans chemin soufflé.

Le premier réel liste previous_step.node.json/.ts sans les lire. Aucune découverte
spontanée de la procédure de déclaration TS n'est acquise par ces noms seuls.
Système rendu et catalogue complet par rôle sont dans les entrées modèle, pas
reconstruits depuis le seul système générique. Aucun hint concession ajouté.

## Contrôle natif TS depuis les seules interfaces publiques

Source8c7143da36, hôte de tâche vierge profil réel identique, fournisseur interdit.
Entrée list_declarations sans argument ; le contrôle choisit un exemple.node.json
retourné, le lit par read_declaration, puis lit le TS désigné par sa propriété
script. Pas de lecture du code source rag3weaver dans ce parcours.
Le schéma public donne inputs/outputs/config et la fonction run({inputs,config}).

Par declare_set, le contrôle déclare atomiquement un nœud neutre, son TS, un graphe
et l'outil au manifeste. Le rechargement réussit ; le catalogue relu contient
neutral_probe. L'invocation PAR CET OUTIL réellement offert, objet contenant40,
configuration par défaut2, retourne **42**. **1/0/0,2.13s,rc0**,0constructeur
fournisseur ; sous posteCPU32G. Cela prouve une capacité de plateforme, pas une
conception par l'agent du premier réel ni le rafraîchissement du catalogue LLM
au milieu d'une même génération.

Preuves PC : R/banc-concession-public-node-20261203/public-example-evidence.json,
public-neutral-declaration.json,public-neutral-invocation.json,object.log/rc.
Premiers refus conservés : E0597 du harnais (run.log) ; puis paramètre de graphe
json envoyé à tort comme entier (fixed.log). Correction du contrôle en objet
cohérent, pas assouplissement validateur. Les JSON de détail portent le dernier
passage ; les logs et notes conservent les refus antérieurs.

## Premier chaînon manquant pour le hint/recherche proposé

Le catalogue du premier réel n'expose pas de recherche FTS des noms/descriptions
de nœuds. list_declarations n'a aucun argument ; search_code cherche du code ;
schema décrit entités/relations, graph inspecte un outil/réaction/composant.
Ces outils ne sont pas rebaptisés recherche de nœuds. Le chemin faute→hint→appel
FTS réel→ID autorisé→graphe corrigé n'est donc PAS qualifié. Suivi existant,
contrat catalogue effectif attendu côté architecture/déclaratif ; aucune seconde
implémentation ni paid introduits par ce constat.

Cible Lucie consignée, non livrée : FTS noms/descriptions avec filtres courants ;
hint dirigé vers l'AGENT donnant un vrai nom d'outil et ses vrais arguments. Après
résultats insuffisants, l'agent peut élargir explicitement aux déclarés courants,
builtins autorisés ou les deux. Ni recherche automatique, ni filtre levé, ni type
corrigé/exécuté en silence. Pour coquille sans résultat FTS : mot fonctionnel.
Aucun type interdit/étranger divulgué.

Autres cibles, distinctes de l'existant vérifié : aide calculée depuis signature
déclarée même avant script valide (inputs/config/forme retour), mise à jour après
renommage d'un port ; aide GraphNode dérivée de référence/paramètres/résultat d'un
graphe trouvé et refus explicite sous politique restrictive. GraphNode n'est pas
annoncé au premier réel et donnees.graph_runs ne l'autorise pas en libre.
Le repère LLM structuré de Lucie n'a pas été injecté dans la baseline ; LlmNode
n'est pas dans la liste autorisée de ce gabarit donnees. Aucune obligation LLM,
aucun mapping/taux/exemple concession fourni au modèle.

## Normalisation : comparaison et auteurs indépendants

Juge Python :7contrôles unitaires verts après rougesd03f/930e et correction du
partage d'objets du harnais8a339. Ces contrôles ne prouvent pas un livrable agent.

Exécuteur TTYf18e19c86531065b1774e156911af3338db71bc7 :4/0/0 natifs,validation-
0u44kkl0 VERT. Reçus natifs consommés sans rejouer : manifeste ET graphe relus,
SHA avant/après, appel nommé/runID réels, copie isolée,0appel modèle du graphe,
aucune règle fournie par le caller. Le banc rapproche les contenus/hashes et
compare réellement les réponses : HT200→240,TTC333→333,inconnu→null,VERT ; valeurs
200/0 fautives rejetées. MémoOLD120 :VERT sur ancien contrôle synthétique mais
ROUGE pour nouveauxIDs. ABSENT retourne explicitement absence sans ouvrir DB.

Preuve dérivée : R/banc-concession-normalization-20261203/native-control-judgements.json.
Aucun faux agent_write/read_declaration ni call_id d'auteur fabriqué : le juge
complet conserve NONQUALIFIÉ pour l'auteur agent. Ne pas appeler ce schéma de
contrôle {ref,base,prix} le schéma XLSX réel, ni prétendre que le mémoOLD120 a
passé l'oracle des14voitures. TTY sollicité pour étendre ces contrôles au vrai
schéma documentaire et à un négatif qui passerait le stock d'origine, en
réutilisant son exécuteur et la référence uniquement comme contrôle clairement
étiqueté, jamais comme règle livrée au modèle. Aucun bundle agent réel n'existe
à qualifier : son écriture a été refusée et aucun normaliseur n'est déclaré.

## Vérification dans le HOME privé et aide effectivement visible

Même binaire/code8c714, cette fois sous HOME privé vierge, TMPDIR court et
confinement : **1/0/0,2.12s,rc0**,validation-lktmw28s VERT0/restes[]/nettoyétrue.
Les trois ModelSource sont comparées EXACTEMENT au profil du premier réel ;
result42,0fournisseur, registre commun inchangé16appels réglés. Preuve PC :
R/banc-concession-public-node-private-home-20261203/verdict.json. Pas dépendant
d'un profil personnel ou d'un accès au code source de rag3weaver pour ce parcours.

La vraie entrée modèle contient DÉJÀ une aide générique : « You work on a declared
backend » puis manifestes/graphes/schémas/nœuds scriptés/vues listables et lisibles,
declare/declare_set pour les modifier et refus avec fichier/ligne. Ne pas dupliquer
cette aide en la présentant comme manquante. Elle coexiste avec la consigne de
ne modifier les déclarations de la machinerie IDE que si l'utilisateur demande
le backend lui-même. Cette frontière de langage est un élément observable de
l'orientation, pas une causalité expérimentale prouvée du choix Python.

Le modèle lit réellement le README backend10071caractères, orienté code/index/
workspace, et le manifeste ; il ne lit pas les exemplesTS listés. Provenance,
paragraphes exacts et descriptions réellement offertes sont dans actual-guidance-
review.json et actual-backend-readme.md du premier réel. proof-supplement.json
SHA db4bb7648a77b96960aec751dca6fa99af07e8dbfd83013881d3582dcf3cd278
référence le manifeste initial IMMUTABLE, sans réécrire ses empreintes.

Export HD du premier rouge disponible PC :
~/.cache/rag3weaver-build/démos/2026-12-03/concession-deepseek-699c0be587-premier-rouge-HD.webm,
SHA8085d891f9563d012dc6d323535c15faa223d2ac60de9f0c669b1001b3021f1a,
notice de lecture voisine. Aucun nouveau film ou appel réel pour les contrôles.

## Complément documentaire TTY rapproché sans rejeu

Source TTY e275ef81db1bfe25ae7de48d0b39ac9e95d33c69, natifs5/0/0,
validation-awmyu2da VERT. Reçus réels consommés par le comparateur partagé du
juge326b5c0861 :14références historiques VERT,3lignes inédites de MÊME schéma
XLSX VERT (HT12345→14814,TTC23456,inconnu absent/null). Seules Réf/Prix changent.
Mémo des14sorties :VERT sur stock réel et6réponses de l'ancien oracle,ROUGE sur
les3inédites. Conversion fautive et inconnu=0 sont rejetés. Manifestes/graphes
lus et SHA avant/après, arguments de données seuls, copies isolées et runID
rapprochés ; aucune règle fournie au replay, aucun modèle appelé.

Preuve PC : ~/.cache/rag3weaver-build/banc-concession-normalization-20261203/
documentary-native-judgements.json, SHA256
104738e891cfad29966e623b13504d2072293defbd26ef617a23ee16cc6d6209.
Reçu source normalization-documentary.receipt.json SHA256
ac09da4f2f5fed5cc3fd2d91b9ed8888e3b99d54817b820a46c21713323520ea.
Cela remplace l'attente du complément documentaire ci-dessus, pas ses bornes :
origine synthetic_documentary_control_not_agent_delivery ; auteur/livrable
agent du premier réel toujours NONQUALIFIÉ. Aucun faux reçu declare/read.
