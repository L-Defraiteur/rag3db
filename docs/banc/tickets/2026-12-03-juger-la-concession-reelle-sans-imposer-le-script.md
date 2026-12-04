# Juger la concession réelle sans imposer le script des doubles

- **État** : ouvert — distinction identifiée en lecture source avant toute dépense concession
- **Famille** : produit
- **Gravité** : éviter un faux rouge ou un verdict prêté au produit sur un parcours réel correct
- **Atteignable en service** : non pour ce juge de banc ; concerne la qualification du parcours produit
- **Touche rag3weaver** : oui, juge de banc et extraction des reçus réels
- **Pour** : Banc ; contrat du juge partagé à coordonner avec TTY sans édition concurrente
- **Signalé par** : Banc, reprise du premier film concession qualifié5279599f28

Parent équipe : 2026-12-02-deux-agents-terminent-une-petite-tache-dans-l-ide.md.
Lien : [capture partagée](2026-12-03-filmer-la-concession-dans-le-fil-ide.md).

## Constat source

judge_complete du helper8a4 vérifie le scénario scripté complet : résultats aux
positions9/12/18, première requête volontairement limitée puis retour correctif,
et présence d'un prompt précis « Corrige le filtre ». Ces assertions sont utiles
pour son témoin déterministe. Elles ne doivent pas devenir l'oracle d'un modèle
réel qui produirait directement un filtre correct ou un chemin plus court.
La donnée attendue reste STRICTEMENT attendu-sur-demande.json, SHA27b7e53d506dbd8ed9e3df2b96206efaaaac209ce5617e3521ca12e241b9fc8c,
côté juge uniquement. Aucun statut ni résultat du juge fourni aux agents.

## Critère avant la future tentative réelle

Séparer la validation du scénario scripté de l'oracle métier : filtre et fiches
sur les mêmes données, prix HT/TTC et hybrides, inconnu ≠ zéro, preuves et clôture
quand elles sont effectivement demandées. Consommer les reçus des vrais outils,
associés par tool_call_id et protocole réellement annoncé ; ne pas supposer
les positions du vecteur ni imposer un détour ou une erreur au modèle.
Comparer le parcours réel au chemin de référence, accepter une variante plus
courte correcte et signaler les étapes non prouvées. Le produit doit lui-même
annoncer son résultat, le juge ne l'ajoute ni au fil ni aux tickets.
Prévoir un témoin positif plus court correct et un négatif prix/inconnu faux.
Conserver le juge strict actuel pour son scénario scripté, sans lui emprunter
un vert de parcours réel. Pas de nouvel appel payé pour qualifier ces juges.


## Précision directe de Lucie : recherche dans le catalogue

Aucun appel réel concession parti au moment de la précision. Original §4 :
84octets, SHA041ac5350e395f8d68f33abd9651608c74365dbb3191b99014dd768355bff6aa.
Conserver ce texte ; ajout autorisé mot pour mot : « Je veux aussi pouvoir
décrire la voiture que je cherche et retrouver les annonces correspondantes. »
puis seulement les chemins réels des pièces vérifiés par outils. Garder original,
message effectif, provenance et empreintes séparés. Pas le prompt scriptéfe8
qui impose délégation/tickets, aucune recette d'implémentation ajoutée.

Le juge filtre/fiche est INSUFFISANT pour ce besoin. Tester le catalogue livré
avec une requête naturelle distincte du prompt, passée telle quelle à son
interface de recherche ; recouper références et fiches avec le stock. Recherche
de fichiers/Scope ou traduction par le juge vers un simple filtre ne prouve pas
la recherche catalogue. Verdicts séparés : filtre/fiche, recherche naturelle,
délégation réelle. Une absence de délégation n'invalide pas automatiquement le
catalogue mais ne constitue pas une réussite d'équipe.

Prévol sources6261fdd08b : list_files voit bien les deux pièces, mais le
contrôleur de commandes classe Python en écriture et demande un accord Auto.
Ne pas demander d'accord ni contourner la porte : utiliser l'outil de lecture
file, reconnu lecture seule, pour vérifier l'ouverture des chemins ; les hashes
se calculent ensuite sur ces seules pièces privées autorisées. Aucun modèle lancé.

## Reprise PC : extraction des reçus, avant raccord réel

Preuve indépendante coordination sur707f :
`~/.cache/rag3weaver-build/coord-controles-juge-concession-HDVXGt/{source,rc,controles.log}`,
8contrôles Python verts/rc0. Preuve Banc concordante :
`~/.cache/rag3weaver-build/banc-concession-reprise-20261203-1651/oracle-tests.log`.
Ce sont des contrôles du juge, pas une preuve d'interfaces métier réelles.

Premier raccord : lire transcript.persisted.session.turns et mailbox réels,
apparier appels/réponses par tool_call_id, refuser collisions et backend nommé
sans reçu created_backend ; conserver les appels sans réponse. Aucun résultat
Callback ni position de tableau. Sans argument backend, conserver l'origine de
tâche : créer un backend n'est pas exigé. La sélection des sondes métier et leur
exécution indépendante restent à raccorder avant Vertex (porteur Banc).

### Résultat de reprise : collecteur491443984a

Première préparation04296 : import absent, pas un rouge fonctionnel ; conservé
`receipts-before.log`. Frontière ca5f410b7a : 5contrôles joués, 3FAIL/2ERROR
fonctionnels (`receipts-red.log`). Raccord491443984a : 5/0/0, rc0
(`receipts-green.log`). Preuves privées PC :
`~/.cache/rag3weaver-build/banc-concession-reprise-20261203-1651/`.

Application à actual-evidence.json du produit scriptéfe8 : 20appels/réponses
appariés par ID, aucun appel sans réponse ni réponse isolée ; résultat
`product-receipts.json`, SHA de la source conservé. Aucune lecture des champs
results/child_results/offered du callback pour produire ces reçus. Ce contrôle
ne prouve ni recherche naturelle ni exécution réelle DeepSeek.

Premier blocage effectif, porteur Banc : backend nommé issu du mailbox prouvé,
mais identifiant réel encore à résoudre sur l'hôte vivant ; ne pas remplacer
cet ID par le nom ou le chemin. Même résolution nécessaire pour le backend
origine de tâche. Ensuite sondes indépendantes sur les interfaces publiées,
requête naturelle inchangée, puis raccord du profil réel/fabriques campagne au
lancement UI gardé. `preflight-verdict.json` BLOCKED, aucun appel payé lancé.
Les huit contrôles coordination restent utilisables tels quels, aucun audit
budget global ajouté comme préalable. Ticket site77aa distinct inchangé.

### Raccord des identités sur l'hôte vivant

Raccord natif dans concession_ide_tests : hosted_by_id de la tâche réelle,
resolve_created_backend avec l'autorité mailbox par nom ET manifeste, même Arc
hébergé, puis ouverture with_backend_id. Aucun calcul de hash de chemin dans
le juge, aucun ID Callback. Nom voisin non créé refusé. Rejouer le seul parcours
scripté déjà disponible permet de vérifier ce raccord ET l'enregistrement des
prompts/outils707f, sans dépense. Artefact : live-backend-identities.json.

Première compilation47c : E0277 ToolDef non Serialize dans l'enregistreur707f,
aucun témoin exécuté/aucun modèle. Correction locale au banc : réutiliser
ToolDef::to_openai_json, forme offerte au client, sans changer runtime ni outils.
Refus conservé au dossier banc-concession-live-ids-20261203-1801. Ce refus de
compilation n'est pas annoncé comme rouge fonctionnel du produit.

Identités7bb : témoin complet1/0/0,100.36s, rc0. IDs ouverts sur même hôte :
origine99beca390f5a, atelier-vo20e349cbf790. 35entrées modèle conservées avec
système rendu/outils (20orchestrateur,14analyste,1scout). Nouveau raccord sondes :
appels client séparés après livraison, run_graph sur l'ID résolu, déclaration
publiée relue et contrat fixture SelectRecordsNode seul vérifié avant appel.
Filtre+deux fiches ; pas de recherche naturelle inventée. Ces noms/champs sont
ceux du scénario scripté, PAS une hypothèse imposée au futur modèle réel.

Sondes produit b8b : l'appel réel du juge rencontre AttributeError sur
natural_search:null. Témoin à publier : absence explicite de recherche et
absence de tous reçus doivent rendre NONQUALIFIÉ, pas lever une exception ni
inventer un faux ROUGE par ensemble de backends vide. Portage Banc, sans appel
modèle supplémentaire. Refus brut judge.log conservé dans dossier sondes.

### Bilan PC après sondes et correction du juge

Source b8b84c9502 : témoin natif1/0/0,83.98s,rc0. Dossier privé PC :
`~/.cache/rag3weaver-build/banc-concession-customer-probes-20261203-1801/`.
live-backend-identities.json prouve les IDs réellement ouverts ;
independent-customer-probes.json contient 3nouveaux appels client et leurs vraies
réponses, indépendants du transcript agent et des résultats Callback. Le juge
corrigé1030add9a4 rend filter/known_card/unknown_card/same_backend tous vrais,
verdict global NONQUALIFIÉ car recherche naturelle absente. La délégation de
ces seules sondes est NONOBSERVÉE : ce n'est pas une négation du témoin équipe.

Régression juge65c116 : 8PASS/1ERROR attendu sur null ; correction1030 :9/0/0.
Le refus de compilation47c et l'exception juge initiale restent conservés.
Export de ce passage vérifié ffprobe1920×1080 ; pas de nouvelle qualification
visuelle du travail enfant ni reprise persistante prétendue. 35générations
locales seulement ; registre campagne SHA b75f27168ed62a08db0eec948ee5ee5d0927995113288417a26c52bfaa6e4b41
inchangé. Observation fraîche : six appels A17 réglés, aucun engagement ouvert,
0.00953016USD du jour, reste journalier9.99046984USD ; monthly_cap0.1 borne
la marge actuelle à0.09046984USD. Ne pas relever ce plafond.

Nouveau prévol : `preflight-verdict.json` dans dossier sondes ; le verdict16:53
n'est plus le point de reprise. IDs et sondes structurées acquis. Suite toujours
Banc : raccord profil réel/fabriques campagne sans repli scripté et sondes sur
l'interface naturelle effectivement livrée. Aucun autre propriétaire bloquant
identifié, aucune demande de GO ni appel payé ajouté. Le futur site77aa reste
indépendant et n'est pas ajouté à la demande utilisateur.

### Précision directe Lucie18:43 et reprise du raccord Vertex

L'absence de recherche naturelle du catalogue SCRIPTÉ est un constat, jamais un
préalable métier à la dépense. Le juge sait rendre NONQUALIFIÉ pour absence ; il
doit sonder le catalogue réellement construit et rapporter l'échec. Pas d'audit
extérieur ni décision métier supplémentaire requise. Banc seul porte la suite.
Réemploi du connecteur campagne A17 qualifiéfcf3a332 : déclaration d'ouverture
Lucie (pas certificat G), chemin commun inchangé, sans retry, un seul Metered.
Profil3b injecté AVANT copies/résolution ; toutes fabriques brutes remplacées
explicitement, gardes capture/source hors client paresseux. Capture réelle sans
ralentissement artificiel. Publication avant qualification et avant tout payé.

Raccord Vertex359d311056 publié, compile réussie ; prévol0/1/0,0.16s,Cargo101.
Nouveau blocage réel identifié à l'ouverture models.llm, distinct des anciennes
sondes : [frontière de connexion avant capture](2026-12-03-le-profil-vertex-se-connecte-a-l-ouverture-avant-la-garde-capture.md).
Archi frontière runtime/TTY helper à coordonner ; Banc ne passe pas d'ADC à la
connexion brute pour transformer le refus en vert. Zéro appel concession,
marqueur première tentative absent. Aucune réussite métier exigée pour dépenser.

## Livrable de normalisation : déclaration agent, persistance et généralisation

Demande directe Lucie relayée à la reprise : séparer le résultat catalogue de la
preuve que les agents écrivent, déclarent et conservent leurs propres règles
au gabarit du backend. Le double TTY fournit TRANSFORM, alias, en-têtes et HT×1.2
en arguments d'un run_graph inline load_stock. Aucun de ces éléments ni attendu
ne doit être accessible au réel, y compris via recherche du dépôt. Le réel ne
reçoit que but et deux pièces, puis choisit ses règles par lecteurs génériques.
La référence scriptée reste historique inchangée, pas un livrable prêté au réel.

Verdicts indépendants : catalogue filtre/fiches/recherche ; délégation ;
normalisation déclarée/persistée par l'agent ; généralisation à données inédites.
Des prix corrects sur le stock d'origine ne prouvent pas la dernière propriété.
Juge hors conversation : relire déclaration effectivement livrée par outil,
rapprocher l'écriture/declare réelle et le contenu relu ; figer son SHA ; rejouer
SUR COPIE par graphe nommé conservé, sans fournir transform/alias/taux depuis le
juge et sans réintervention d'un modèle. Lignes inédites de même schéma : prix
TTC/HT nécessitant conversion, prix sur demande ≠ zéro, références nouvelles.
Négatif requis : déclaration qui réussirait par réponse mémorisée sur l'ancien
stock mais échoue aux lignes inédites. Un graphe inline non conservé est une
absence de preuve de persistance, même si les 14 annonces étaient correctes.

Banc porte contrat/verdict ; TTY sollicité pour exécution native réutilisable de
la déclaration sur copie et témoins locaux, sans modifier la référence ni lancer
un fournisseur. Conserver les reçus de déclaration/lecture/exécution avec IDs,
backend/copie, SHAs avant-après et réserve/génération modèle zéro. Aucun verdict
injecté dans l'IDE/tickets produit. Qualification du juge sans repayer ; aucune
nouvelle dépense réelle lancée pendant cette préparation.

Contrôles du juge séparé normalisation : d03f550aab rouge3FAIL/4PASS.
Implémentation930e071cf6 :6PASS/1FAIL, diagnostic harnais uniquement : les données
attendues et réponse synthétique partageaient les mêmes objets Python, le cas
négatif modifiait aussi son oracle. Correction du harnais par copie indépendante,
sans assouplir les conditions du juge. Les deux sorties sont conservées dans
R/banc-concession-normalization-20261203/{red.log,green.log} ; les contrôles
restent unitaires, jamais présentés comme une réexécution native livrée.

### Découvrabilité observée, sans souffler la solution

Précision Lucie : demande minimale prévue conservée (but observable et chemins
des deux pièces). Si brief ultérieur, seulement chemin d'un brief métier sans
conception. Aucun nom de nœud, schéma, backend, procédure ou règle ajoutés au
prompt utilisateur OU système. Les descriptions/docs produit génériques restent
accessibles normalement. La solution de référence et attendu restent juge seuls.
Système générique baseline, rendu exact et outils offerts par rôle conservés.

Après tentative, rapprocher par call_id/acteur/run : catalogue de capacités
réellement offert, recherches/lectures effectuées, réponses effectives, premier
manque éventuel. Le récapitulatif cherchable des possibilités du backend est une
hypothèse à vérifier sur cette trace, pas un préalable ni un motif pour un appel
payant supplémentaire. Aucun guidage concession ajouté pour compenser une
capacité mal découverte. Film/trace/coût restent conservés même au rouge.

Coordination TTY : aucun bundle DB réel annoncé à tort ; pas encore de catalogue
réel concession. Première qualification de l'exécuteur sur contrôle natif
synthétique persisté et négatif mémorisant le vieux stock, étiquetés contrôles.
Futur bundle figé, invocation nommée et bindings de DONNÉES seront ceux du vrai
livrable observé ; le juge ne reconstruira ni transformation ni taux depuis
les appels inline historiques. Une base neuve de copie suffit à une règle pure
qui ne dépend pas des données historiques : aucune copie DB supplémentaire
imposée sans nécessité.

Prévol768274a16a avec runtime f6d002 :1/0/0,2.21s,rc0,source réelle déclarée,
aucun constructeur fournisseur malgré ouverture et demande sans capture.
Avant première dépense : garde Banc supplémentaire compare le PREMIER request
persisté du vrai fil au message303octets autorisé, avant tout SDK ; aucun texte
ou règle ajouté. Contrôle Composer réel sans capture armée : la boîte doit
conserver exactement ce message et toutes générations restent refusées.

Contrôle Composer13f2 :1PASS/1FAIL,7.18s,aucun fournisseur. Diagnostic : collage
multiligne natif sérialisé par Tiptap en paragraphes Markdown ; six sauts de ligne
supplémentaires, aucun mot ni chemin changé. La contrainte303 était une
hypothèse du banc sur la représentation, pas une instruction métier de Lucie.
Ne pas modifier l'éditeur produit ni injecter le message par POST du juge.
Conserver le brouillon303/B544 et la charge réellement envoyée DISTINCTS :
original84 exact, cinq lignes non vides exactes dans le même ordre, seuls
paragraphes vides du sérialiseur tolérés ; tout ajout de méthode est refusé.
Garde vérifie cette identité de contenu avant SDK, conserve texte/SHA réels
et écrit effective-user-message.txt depuis le mailbox, pas depuis le brouillon.
Le refus13f2 reste archivé, pas d'appel payé pour régler la représentation.

Prévol du message01fc9e5dbd :2/0/0,11.73s,rc0,aucun fournisseur. Nouveau contrôle
local d'isolation : mêmes outils du vrai backend de tâche sous call_sandbox_for,
read_file absolu canari juge, commande cat hors domaine vers canari/référence/
attendu, recherche dépôt grep_files. Les résultats restent juge seuls, aucune
conversation modèle ; un accord humain en attente ne vaut pas isolation prouvée.
La doc générique effectivement offerte est archivée avec sa provenance/SHA dans
R/banc-concession-normalization-20261203/generic-guidance-review.json. Gabarit
donnees autorise RhaiNode, PAS LlmNode ; ne pas ajouter le repère LLM de Lucie
comme capacité disponible de ce gabarit. Récapitulatif cherchable reste hypothèse,
pas préalable de réussite. Texte utilisateur et baseline système inchangés.

## Premier réel conservé et suite sans repayer

[Rapport15](../03-12-2026/15-premier-essai-reel-concession.md) : source699c0be587,
parcours ROUGE, métier/normalisation NONQUALIFIÉS, délégation non observée.
Dix appels0.03420102USD, aucune réserve ouverte, reste mensuel0.05626882USD.
Le rc0/validation VERT du banc n'est pas un vert métier. Film HD308.72s inspecté,
preuves surPC seulement. Aucun second essai payé. Snapshot précoce du banc
[suivi distinct](2026-12-03-le-banc-snapshotte-un-essai-avant-la-fin-du-modele.md).

### Découvrabilité : contrôle natif hors ligne à jouer

Les chemins previous_step.node.json/.ts sont listés dans le réel mais aucun
contenu n'est lu par l'agent. Hôte vierge même profil : catalogue public→liste
déclarations→lecture des exemples→declare TS neutre/spec→rechargement→invocation
par outil déclaré. Sources et outils génériques seulement, pas accès au code
rag3weaver, pas de recette concession ni paid. Distinguer : plateforme capable,
indice effectivement offert et découverte/utilisation spontanée par le réel.
Si premier chaînon absent, garder son refus et nommer son propriétaire ; ne pas
simuler un succès par appel caché ou second registre. Banc porte le contrôle de
ce parcours ; exécuteur TTY de normalisation sur copie conservé sans duplication.

### Pistes produit de Lucie, pas fonctionnalités acquises

Aide calculée dès déclaration des inputs/outputs/config d'un nœud scripté,
même si son script n'est pas valide : accès inputs.<port>,config.<param>, clés et
forme du retour, requis/optionnels. Contrat partagé IDE/chat/validateur, aucun
code métier généré. Témoin futur : renommer un port met à jour l'aide sans
redécrire sa signature. Vérifier l'existant avant toute seconde implémentation.

Type mal orthographié : suggestions structurées depuis le catalogue EFFECTIF,
y compris nœuds déclarés autorisés. Garder unknown_node_type/liste permise et
l'erreur ; aucun renommage/exécution implicite. Cas futur : proche unique,
ambiguïté explicite, aucun candidat pertinent, aucune fuite de types interdits
ou étrangers. Piste indépendante, sans paid ni préalable au diagnostic.

Repère générique demandé : « Si une valeur en texte libre demande une
interprétation, tu peux envisager un nœud LLM à sortie structurée. Définis la
forme attendue et prévois le cas où la source ne permet pas de conclure. »
Provenance Lucie relayée C7. Non injecté dans la baseline du premier réel ; ne
présenter cette capacité que si exposée ET gardée, sans fournisseur de repli.

Dernière précision Lucie : première recherche de nœuds en FTS noms/descriptions
du catalogue visible, sans fuzzy ni hybride exigé. Respect strict des filtres
choisis. Zéro résultat/insuffisant : expliquer un élargissement EXPLICITE vers
nœuds déclarés du backend courant, builtins autorisés, ou les deux sans filtre
d'origine ; aucun filtre levé en silence. Type inconnu reste refusé ; pour une
coquille sans résultat FTS, proposer une recherche par mot de fonction, sans
corriger ni exécuter. Consignation de cible seulement, aucun run dédié ni
nouveau préalable concession.

Diagnostic Archi de l'essai publié2f9e0af197df9cf3a15a2a7c49b9b1d7bbbb8864,
rapport Archi03dec/17 ; dérivé PC archi-concession-first-offline-20261203/
diagnostic.json SHAe8fee3448bfc1a8d132c064065c0061243f4fd6d03c4cc58b2162b9f5a77e898.
Le raw LlmCall vient du Finish assemblé, pas des trames SSE individuelles ;
égalité attestée depuis ce stade seulement. length/8192 et absence de coupure
ultérieure restent attestés. Aucune réparation JSON, hausse de seuil ou rejeu.

Correction de la cible hint : il vise L'AGENT, l'invite à APPELER l'outil FTS
réel avec son nom/arguments (terme fonctionnel,périmètre,filtres courants), puis
l'agent lit, peut élargir explicitement et corrige son graphe. Pas recherche
automatique du validateur ni injonction à l'humain. Le catalogue0000 ne fournit
aucun argument à list_declarations ; search_code vise le CODE, schema les
entités/relations, graph inspecte un outil/réaction/composant. Ne pas les rebaptiser
FTS des nœuds. Chaîne future faute→hint→vrai appel FTS→ID autorisé→validation du
graphe corrigé ; lacune si outil absent, sans paid.

Contrôle de plateforme TS ajouté à hôte vierge même profil Vertex, SDK interdit :
chemin de l'exemple DÉRIVÉ de list_declarations, read_declaration du schema et TS,
declare_set atomique d'un nœud neutre + outil + manifeste, publication puis
invocation par NOM OFFERT après rechargement. Aucune lecture du code rag3weaver
par ce parcours ; ni gabarit concession ni oracle donnés. Ce contrôle guidé du
banc ne vaut pas découverte spontanée du premier agent réel.

Premier contrôle TS e84c55712e refusé en compilation E0597 : durées de vie de
l'enveloppe OutilsDuChat temporaire, pas un refus de capacité produit. Rendre
sa variable locale explicite ; log initial conservé au dossier banc-concession-
public-node-20261203/run.log, aucun modèle.

Piste Lucie complémentaire (non implémentée) : pour un GRAPHE trouvé, aide de
composition par GraphNode dérivée de sa vraie référence, paramètres et résultat ;
dire explicitement quand la politique courante l'interdit. Le premier message
réel n'offre pas GraphNode ; donnees.graph_runs.nodes ne l'autorise pas en libre.
Témoin futur public : recherche graphe→appel proposé dans parent→résultat, puis
refus sous politique restrictive séparée. Aucun élargissement de droits, aucun
nouvel appel payé ni copie d'une implémentation existante.

Contrôle TS9406 : catalogue→lecture des deux exemples→declare_set→rechargement
et outil neutral_probe offert tous acquis,0constructeur fournisseur. Invocation
refusée /value:40 is not of type object : le paramètre de graphe json impose
un objet, erreur du harnais qui lui passait un entier. Corriger la valeur en
objet {number:40} et la signature neutre de façon cohérente ; conserver42 attendu,
aucun assouplissement validateur/runtime. Refus natif0/1/0,2.05s, logfixed.log
conservé. Ce refus ne prouve pas une absence du moteur TS.

Contrôle public TS8c714 **1/0/0,2.13s,rc0,0fournisseur** : lire les exemples,
déclarer/recharger puis invoquer neutral_probe→42 acquis sans code source.
[Rapport16](../03-12-2026/16-decouvrabilite-et-rejeu-de-normalisation-hors-ligne.md)
sépare plateforme, indices offerts et usage effectif du réel. Recherche FTS de
nœuds toujours non exposée ; hints/recherche/composition restent cibles, pas
capacités qualifiées ni prérequis à la dépense déjà faite.

Reçus TTYf18 natifs rapprochés sans rejeu : positif inédit synthétique VERT,
mémo synthétique ROUGE,aucun modèle. Auteur agent reste NONQUALIFIÉ. Limites
schéma toy/OLD120 explicitées ; extension au schéma réel et ancienstock14 demandée
à TTY, même exécuteur. [Asset absent sous HOME privé](2026-12-03-le-home-prive-du-banc-oublie-le-tokenizer-granite.md)
ticketé pour correction gratuite distincte. Premier payé reste immuable.

Vérification TS dans le HOME privé du réel : même profil3sources EXACT, résultat42,
0fournisseur,1/0/0/2.12s,Commonlktmw28sVERT/restes[]/nettoyé. Preuve PC
R/banc-concession-public-node-private-home-20261203/verdict.json. Aide générique
de déclaration déjà présente dans le système rendu effectivement reçu ; texte
et provenance conservés actual-guidance-review.json, pas de doublon/hint ajouté.
Frontière « declarations=machinerieIDE, ne modifier que pourbackend demandé »
notée sans prétendre une causalité du choix Python. Rapport16 distingue tout.
Native14-véhicules/mêmescolonnes encore portéTTY (061c96ea15 en qualification),
pas acquis par le contrôle toyOLD120 ; aucun paid pour cette extension.

Complément TTYe275ef81db1bfe25ae7de48d0b39ac9e95d33c69 qualifié5/0/0,0.28s,
Commonawmyu2daVERT : vraisheadersXLSX,15lignes/14refs ;3clones modifient seulement
Réf/Prix. PositifpersistéHT12345→14814,TTC23456,inconnuabsent/null. MÉMO14sorties
originales intégrales passe ancienstock/ancienattendu puis échoue inédits.
Référence,runner et4pièces inchangés ; gettertest-only ne donne rien au modèle.
Le banc extrait le comparateur de données DÉJÀ utilisé par son juge pour appliquer
EXACTEMENT le même calcul à ces reçus natifs, sans copier le normaliseur ni
fabriquer un auteur/callid agent. Source/manifestes/graphes/runID restent natifs.

## Deuxième parcours borné — prévol du 4 décembre Paris

Jour à déterminer par Ledger UTC, pas minuit Paris. Même demande métier/pièces,
modèle/région/8192tokens/Scope120s et garde capture ; aucune aide concession ajoutée.
Hypothèse avant fournisseur : la source modeles.json désormais indexée permet
une recherche réelle indexed/BM25 et sa relecture sans index pas prêt ; mesurer
si le modèle utilise cette capacité et conçoit/livre autrement. Cela ne prouve
pas que l'absence de tokenizer a causé le choix Python. Pas d'aide produit
nouvelle non qualifiée, ni de recette de nœud/mapping/taux dans le prompt.

Contrôle discriminant gratuit préalable : vrai search_code indexed sur une
valeur de la pièce, passage/chemin attendus, vrai read_file et capture HD prête,
0fournisseur. Ce search_code lit les SOURCES, ne qualifie pas la recherche
naturelle du CATALOGUE demandé, qui reste une sonde métier séparée du juge.
Si refus ou manque de passage : aucun payé ; diagnostic sur le même ticket.

Le premier marqueur est conservé et toujours bloquant pour sa propre entrée.
Une entrée explicite second_deepseek_concession_attempt possède son propre
marqueur create_new concession-second-attempt.started ; pas de suppression,
renommage, paramètre arbitraire ou contournement du premier. Film/traces du
second dans un dossier distinct ; son prévol et ses refus également distincts.
Plafond effectif=min(0.10USD,solde mensuel,solde journalier) sans modifier prices.

### Prévol second acquis, hypothèse figée avant client

Source4077ea7c51,1/0/0,3.29s,validation-dtkywcl4 VERT. Vrai search_code
mode indexed/BM25 retourne1passage de pieces/modeles.json ; pas un scan ni une
recherche dans le futur catalogue. Avertissement de lecture eventual pendant
écriture conservé : passage validé présent, pas de prétention dense/instantané
sans écriture. Source/132lignes relues,0fournisseur. Capture réellement encodée
1920×1080/25fps/2.24s,frame durable avant provider. Le VRAI launch.sh exporte
les deux assets avant HOME et l'entrée paid revérifie les chemins déclarés.
Prévol : R/banc-concession-second-preflight-20261203-utc/preflight-verdict.json.

Ledger relève encore2026-12-03UTC,16appels réglés,0réserve :0.04373118USD
jour/mois ; restejour9.95626882,restemois0.05626882,capmensuel0.1inchangé.
Le maximum effectif de cette tentative est donc0.05626882USD, jamais0.1de plus.
Pas de remise à zéro à minuit Paris, pas de modification prices/ancienLedger.

Hypothèse mesurable : avec la MÊME demande et une pièce indexée/retrouvable,
le modèle utilise-t-il cette disponibilité puis livre-t-il un catalogue et une
recherche naturelle vérifiables ? La réponse peut rester négative. Aucune
nouvelle aide produit, recette métier ou consigne de déléguer n'est fournie.
Différence d'infrastructure démontrée, pas de causalité du premier choix Python.
Un SEUL essai explicite second est prévu, dossier distinct
R/banc-concession-deepseek-second-20261203-utc ; premier marqueur/film immuables.
Même8192/120s,modèle/région/medium/without_retry,guards/capture/juge inchangés.

### Deuxième tentative terminée, sans suite payante

[Rapport du4décembre](../04-12-2026/01-deuxieme-parcours-concession.md).
Source4077ea7c51/lancementa08d42339f, conservation1/0/0/382.47s, Commonj1n6si2i
VERT/restes[]/nettoyétrue. MissionROUGE, catalogue et normalisation NONQUALIFIÉS,
aucun inspecteur délégué.10outils d'inspection ; Python/openpyxl échoue(code1),
puis admission suivante refusée sur monthly_cap.7règlements,0.01385112USD,
totaljour/mois0.05758230,0réserve,restemois0.04241770 (jourUTC3décembre).
FilmHD251.48s vérifié/exporté ; arrêt quota non visible dans le cadrage final,
[ticket](2026-12-04-le-fil-concession-ne-montre-pas-l-arret-sur-quota.md).
Premier essai/film/marqueur intacts, second marqueur conservé, aucune troisième
tentative engagée. Prochaine analyse gratuite : volume fixe/réservation et accès
aux lecteurs génériques depuis le catalogue offert, sans recette concession.

### Analyse gratuite des réservations et entrées — reprise

Banc seul, aucune troisième tentative, pas de fournisseur ni modification de
plafond/réserve. Rejouer uniquement le calcul input_bound sur les Turn et ToolDef
capturés, comparer aux5réservations orchestrateur réellement écrites avant de
conclure pour l'entrée refusée. La représentation utilisée est le Debug Rust
(donc octets), PAS un comptage réel de tokens. response_format absent du relevé :
cas orchestrateur None à recouper par la construction d'options et les5calibrages ;
les scouts restent hors conclusion exacte si ce champ ne peut être restauré.

Reconstituer aussi le Ledger à l'INSTANT du refus, pas seulement après tous les
settle : un scout encore ouvert peut immobiliser plus que sa facture finale.
Mesurer catalogue/instructions fixes et historique, scénarios de suppression de
reçus redondants avec appels/réponses appariés, outils TOUS conservés. Une mesure
contrefactuelle de contexte n'est ni un parcours modèle prouvé ni un changement
appliqué à l'essai. Les preuves historiques restent immuables, compléments séparés.

### Analyse gratuite terminée : réserve concurrente et poids fixe

[Rapport02](../04-12-2026/02-reservation-et-decouvrabilite-concession.md),
source5cf497947a,1/0/0/0.02s,validation-70hhnrtf VERT/restes[]/nettoyétrue,
5réservations réelles recalculées EXACTEMENT. Aucune génération/Ledgerwrite.
Entrée refusée102257unités Debug+sortie8192→réserve0.04050750USD. Àl'instant
du refus :0.05541870réglés+0.00561090scoutouvert→0.10153710projetés,refusjuste.
Le solde FINAL aurait permis cette somme (0.09808980), ce qui corrige une phrase
initiale du rapport01, pas les preuves/coûts/verdicts historiques. Jamais libérer
la réserve du scout avant son settle pour faire passer le principal.

Préfixe initial75684unités=74.01%borneentrée ; catalogue41outils62201unités,
système12156.3listings évités économisent3123unités, insuffisant ; inspection
backend.json évitée12006, suffisante arithmétiquement, PAS parcours agent prouvé.
41outils intacts dans toutes les variantes, pas de changement max_tokens/borne.
Racine effective sans lecteurs documentaires ni run_graph/AgentTurnNode directs,
mais avec déclaration/création : ne pas confondre disponibilité native TTY et
découverte depuis ce catalogue. template n'énumère pas les gabarits ; description
notebook/memory/code. Cas à qualifier gratuitement : discovery générique et
listing prefix/depth/view, sans ajouter recette métier ni réduire les capacités.
Le quota n'est pas distant Vertex ; son message arrondi masque les millimes.

UI : coordination séparée acquise avec Archi, frontière projection confirmée
si reprise attribuée, aucun verrou/diff. Témoin futur exact4077/993,
mailbox→API→DOM/isolation ; ED à recouper avant modification, useAnchor/ACK à
préserver. Aucun travail UI implémenté dans cette analyse, aucune troisième
exécution réelle, registre historique et deux films intacts.

### Contrôle outillé de découverte depuis41outils, sans modèle réel

Réutiliser DealerFixture/Etanche/Agent existants, double local explicite (pas
Callback renommé Vertex), avec égalité exacte du catalogue initial41contre la
capture réelle. Le conducteur ne connaît ni nom données ni chemin de solution :
list_declarations/list_files, lectures des contrats retournés, puis premier
nom de gabarit extrait de la description effective create_backend. Lire ensuite
le contrat du backend réellement créé par les seuls arguments effectivement
exposés. S'arrêter au premier chaînon manquant, préserver refus et catalogue
avant/après. Aucun nouvel exécuteur, fournisseur, oracle monté ou source interne
accessible aux outils ; résultat = contrôle de contrat, pas découverte autonome
par modèle réel. Archi garde le ticket UI d'arrêt, aucun chevauchement Nav/film.

### Découverte outillée : premier chaînon manquant prouvé

[Rapport03](../04-12-2026/03-decouverte-outillee-et-premier-raccord-manquant.md),
sourceb4303eb781,0/1/0/6.42s,Cargo101,Commonvumcpg3n ROUGE mais nettoyé/restes[].
Même41schemas EXACTS que le réel. Vrais listings/lectures publiques, gabarit
notebook extrait de l'aide (pas nom données injecté), vraie création/copie XLSX.
Catalogue reste41sanssélecteurbackend ; read_declaration du manifest réellement
renvoyé refuse le chemin dans le backend courant. Pas de lecteur/échantillon
atteint, pas de contournement par argument hors schema ou appel direct hôte.
[Ticket fils runtime](2026-12-04-le-catalogue-du-pas-ne-revele-pas-le-backend-qu-il-vient-de-creer.md).
Défaut borné au même pas : pas d'affirmation sur une frontière de pas ultérieure.
Façade Etanche/created_backend_tools à coordonner avant correction ; aucun patch
runtime/UI/Nav/film, ni nouveau fournisseur, troisième essai ou exécuteur.

### Raccord ED repris : contrat lisible, lecteur pas encore découvert

[Rapport04](../04-12-2026/04-reprise-discovery-sur-le-pin-ed.md), composition
f2bb4befa2 sur WT neuf Banc04-12-2026-public-discovery-ed, pinEDd5f6cf1392.
Initial41schemas exacts ; même pas : création depuis notebook nommé dans
l'aide, enum backend réellement proposée, manifeste et README créés relus.
Ancien blocage levé ici, pas d'intégration master annoncée.

Arrêt au prochain rouge : carnet notebook sans lecteur documentaire direct
dans les contrats offerts ;0/1/0/6.43s,validation-13axydgk ROUGE mais nettoyé,
restes[]. Échantillon NONQUALIFIÉ, autres gabarits/extensions non joués.
La création/lecture d'un carnet ne qualifie pas la découverte de TOUS les
gabarits ; prochain raccord à qualifier = découverte publique des capacités/
gabarits pertinents, pas injection de données/nom de lecteur ou solution.
Aucun patch ED supplémentaire, fournisseur, file ou contact autre fil.
Premier refus Node de recette conservé séparément, avant le test natif.

### Reprise avec découverte de gabarits ED9050af69c0

Composition neuve sur Banc04-12-2026-template-capacity/codex-banc-template-capacity-04dec,
basea3e964 conservée. Delta initial explicite : backend_templates ajouté et aide
create_backend changée, autres40définitions antérieures inchangées ; pas égalité
aveugle de42contre41. But/pièces seuls, recherche de capacité document puis
lecture des contrats publics retournés et choix selon format de pièce réellement
listée. Aucun nom de gabarit/lecteur, ligne attendue, oracle ou source interne
fourni au conducteur. Même DealerFixture/Agent/Etanche, callbacks inertes locaux.
Vise metadata, ligne bornée et colonnes d'origine ; premier rouge conservé sans
rejeu aveugle, pas de fournisseur ni nouveau registre/exécuteur/file.

Premier rouge du conducteur2350668d9e conservé :0/1/0/2.25s,
validation-vlhnswec ROUGE/nettoyé/restes[]. Recherche document→code/donnees,
contrats lus, choix par format XLSX réel, création et contrat relu dans même pas.
Erreur de sélection locale : «documentation» a fait choisir backend_templates
comme lecteur, ajout backend hors de son schema refusé correctement. Pas défaut
ED ou absence de lecteur : vrais lecteurs présents dans le catalogue. Correction
DU TEST uniquement : exiger path et enum backend contenant la cible autorisée,
en plus de la capacité ; pas nom de lecteur imposé, pas changement de droits.
Reprise discriminante justifiée après diagnostic, preuves initiales immuables.

### Découverte par capacité ED9050 : ligne brute effectivement atteinte

[Rapport05](../04-12-2026/05-decouverte-par-capacite-et-echantillon-brut.md),
composition neuve8f33d6fc89, WT Banc04-12-2026-template-capacity, branche
codex/banc-template-capacity-04dec. Delta public initial42 : nouvel outil
backend_templates, aidecreate_backendchangée,40autresdefs inchangées.
query document→code/donnees, contrats publics lus ; format XLSX issu de la
pièce sélectionne le gabarit, créé par vrai outil. Contrat créé lu dans le même
pas,47outils rafraîchis, lecteurs choisis par description/schema/enum autorisée,
pas nom injecté : describe_document→document_range, feuille depuis metadata.
Deux rangées brutes/12colonnes et bonne empreinte XLSX vérifiées hors ligne.

Deux rouges du conducteur conservés distinctement :2350668/0-1-0/2.25s avait
confondu outil de documentation avec lecteur, backend hors schema refusé ;
correction par sélecteur de cible, pas de droits relâchés.8f33/0-1-0/2.32s
atteint la plage, mais son assertion attend columns dans Range plutôt que dans
la description. Common1hh14gez ROUGE/nettoyé/restes[]. Pas de replay aprèsce
second constat, pas de verdict natif réécrit. Revue indépendante = accès brut
vérifié, pas succès global modèle/catalogue.

Piège préservé : bandeau pris pour entête par le lecteur par défaut ; vrais
libellés visibles dans row1 et donnée dans row2, sans renommage/normalisation
prétendus. Critère du conducteur à corriger/qualifier séparément (métadonnées
colonnes + valeurs de plage), et distinction entête/données à porter explicitement.
Aucun code métier, réponse, source interne ou backend référence fourni ; pas de
catalogue parallèle, fournisseur, paiement, dépôt ou contact autre fil.

### Vérificateur brut repris séparément, sans produit

Nouvelle tête/WT Banc04-12-2026-raw-sample-verifier, anciens deux rouges gelés.
Module de TEST seulement, predicate historique reproduit puis contrôles sur
les vrais reçus existants : identité document/feuille/requête, colonnes et ordre,
valeurs/positions comparées à l'aperçu du même document. Négatifs autre document,
autre feuille, colonnes réordonnées, valeurs décalées et rangée déplacée, chacun
avec baseline positive exigée. Aucun normaliseur/nom de colonne métier imposé.
Après qualification du critère, un SEUL nouveau parcours natif justifié avec
mêmes outils ; aucune modification produit ou ancien verdict/film.

Contrôle de reçus83ff88c57b :8rouges/0.05s avant correction, puis8878e1f386 :
8/0/0/0.05s,validation-5906ghwl VERT/nettoyé/restes[]. Le critère lit colonnes et
entête dans describe, relie valeurs de range par nom ET aperçu/position du même
document, vérifie path/sha/sheet/start/limit/count. Les négatifs gardent tous une
baseline acceptée avant corruption ; pas d'acceptation vide ou toujours fausse.
Raccord au conducteur seulement après ces8verts ; nouvelle qualification native
UNE fois, même surface42→47 et outils. Empreinte du fichier d'entrée vérifiée
hors du conducteur et jointe au vrai call_id/arguments persistés, jamais fournie
comme réponse au modèle. Bandeau/ligne des libellés/données restent distincts.

### Vérificateur corrigé et unique nouveau témoin brut qualifiés

[Rapport06](../04-12-2026/06-verifier-lechantillon-brut-sans-normaliser.md).
Source23415bd678 sur codex/banc-raw-sample-check-04dec / WT Banc04-12-2026-raw-sample-verifier.
8/0/0 contrôles de reçus après0/8/0rouges, puis UNE nouvelle exécution native
1/0/0/4.92s/rc0,validation-i6s86b8i VERT/restes[]/nettoyétrue. Aucun produit modifié,
seulement module/driver de test. Négatifs document/feuille/ordrecolonnes/valeurs
permutées/positions et requête/source incorrectes refusés, baseline positive.

description et range sont reliés par path/sha/sheet, colonnes et header décrits,
clés des valeurs et positions recoupées avec l'aperçu. Empreinte de la pièce
source calculée hors conducteur, vrais arguments/call_id persistés ; pas de
réponse injectée.12colonnes/2rangées brutes qualifiées. Bandeau/header déclaré,
row1libellés et row2premièredonnée restent séparés : aucune inférence/restauration
d'entête métier, conversion ou normalisation prétendue. Cartographie physique
prise des métadonnées, pas ordre indépendant de la map range.

Anciens deux rouges/verdicts conservés,26fichiers du paquet ancien rehashés0écart,
les deux films réels aussi intacts. Zéro fournisseur/paid, hausse de cap, nouveau
exécuteur/catalogue parallèle ou dépôt. Pas de rejeu supplémentaire après ce vert.

## Suite du 4 décembre — chaîne persistée par le double

Recoupement TTY `4d808c499a` / exécuteur `e275ef81db` : le positif documentaire
est un contrôle synthétique de déclarations écrites par le test, pas une livraison
agent. Le parcours historique `9eaaf77557` exécutait le TRANSFORM en ligne.
Aucun reçu ne prouve leur chaîne commune. Banc reprend sur un hôte jetable PC :
lecture brute publique déjà qualifiée, décisions historiques explicitement scriptées,
écriture et relecture via outils du profil, arrêt attesté puis exécuteur TTY inchangé.
Le juge seul fournit les lignes inédites et l'attendu. Premier refus conservé,
aucun contournement de la capacité étroite de l'exécuteur, aucun fournisseur,
aucun nouveau runner, aucun troisième paiement ni dépôt.

### Premier refus conservé — source `2a2f60e5e5`

[Rapport 07](../04-12-2026/07-normalisation-persistee-par-les-outils-refus-du-rejeu.md) :
0/1/0 en 5,62 s. Le double a réellement déclaré et relu graphe + rattachement,
puis sa boucle s'est terminée. L'inspection TTY confirme DECLARED ; son runner
refuse le manifeste créé (clés declarations/vector_extension hors allowlist)
avant ouverture, sans exécuter les inédits. Attribution/persistance acquises sur
ce témoin ; généralisation NONQUALIFIÉE. Frontière de rejeu à coordonner TTY,
Banc garde le parcours. Arrêt au premier rouge, aucun contournement ni paiement.

### Rapprochement TTY compatible — sans rejeu

[Rapport 08](../04-12-2026/08-rapprochement-du-rejeu-tty-et-des-recus-agent.md) :
source TTY e43487cf4e, reçu natif run graph-1a23ef1d451-4, neuf fichiers indexés
vérifiés, 55 contrôles de provenance/intégrité puis trois lignes inédites vertes
via le comparateur métier existant. Attribution aux vrais declare/read du double,
SHA exacts, fin attestée et zéro génération modèle ; aucune règle fournie au rejeu.
Persistance et généralisation trois lignes du DOUBLE SCRIPTÉ acquises par
rapprochement, pas catalogue complet ni conception DeepSeek. Aucun nouveau run,
paiement ou dépôt. Rouge initial 2a2f60e5e5 et toutes ses preuves inchangés.

## Suite recherche catalogue — 4 décembre

Reçus indépendants `banc-concession-customer-probes-20261203-1801` : filtre et
fiches vrais, recherche naturelle absente. Banc prolonge le scénario complet TTY
sans fixture/runner parallèle : après ses étapes actuelles, déclaration d'une
recherche sur Vehicule via gabarit commun, relecture puis requête neuve conservée
intacte côté juge, fiche du résultat et recoupement documentaire discriminant.
Vise d'abord l'API native, sans prétendre le frontend visiteur/IDE acquis.
Sans service dense, nommer la voie réellement jouée (plein texte BM25 si tel est
le reçu). Aucun attendu ni référence juge dans les réponses du double. PC seul,
pas de fournisseur, paiement, déploiement ou dépôt. Arrêt au premier rouge.

### Recherche catalogue : premier rouge `fcd69a7bfd`

[Rapport09](../04-12-2026/09-recherche-catalogue-declaree-refus-du-graphe-libre.md) :
0/1/0,10,06s. Recherche commune rattachée/rechargée/relue dans le backend créé ;
sonde naturelle neuve inchangée refusée par run_graph (`SearchSourceNode` hors
politique des graphes libres). Filtre/fiches verts dans ce même parcours,
VO-00072 recoupée aux pièces ; recherche et fiche naturelle NONQUALIFIÉES.
Catalogue agent après déclaration sans `search_vo`, façade limitée aux neuf
outils communs. C7 coordonne ED/Archi pour le chemin autorisé d'outil déclaré,
Banc garde le témoin. Aucune permission élargie, aucun appel direct alternatif,
aucun rejeu après rouge. Trois appels agent utiles + une sonde juge ajoutés,
deux répétitions d'arrêt du wrapper conservées. API native distincte du frontend
visiteur non prouvé. Zéro paiement/déploiement/dépôt ; films et preuves précédentes intacts.

## Diagnostic et reprise ED de l'invocation déclarée

C7 attribue la façade, Banc conserve concession_vertex_tests.rs et la sonde ;
Archi n'a pas de diff parallèle mandaté, derniers états Banc/Archi relus.
WT PC ed/04-12-2026-created-declared-reads, branche
cx-ed-created-declared-reads-04dec-r1, parent9050af69c0 (non intégré).
SearchSourceNode appartient à BASE_NODES des outils déclarés ; le graphe libre
reste borné par graph_runs.nodes. Backend::invoke_read existe : capacités
compatibles, pas d'effet/harnais opaque, graphe snapshot-safe, même domaine.
Ne PAS étendre run_graph ni donner toutes les capacités d'un manifeste créé.
Viser une invocation ciblée des seules lectures de données prouvées, capacités
supplémentaires toutes refusées ; propriété issue des créations de CETTE tâche,
autorité de domaine issue du pas hôte, pas des arguments. Contrats pris dans
le catalogue effectif, backend/opération séparés des arguments de l'opération
pour conserver collisions de noms/paramètres et refus de l'origine étrangère.
Les droits d'écriture/fichiers/commandes/modèles restent hors de ce raccord.
Témoin local complémentaire rouge avant fix ; aucun rejeu Banc ni fournisseur,
déploiement, UI, L1 ou dépôt. Pas de second adaptateur enfant.

Premier rouge ED53740047e8 : fixture avant point visé, ValueNode.value attend
json mais paramètre backend déclaré string. Validateur de déclaration correct,
0/1/0,0.75s, validation-sys57pne ROUGE/nettoyé. Gardé dans
journaux-ed/created-declared-reads-20261204-red-v1. Corriger la fixture JSON,
aucun relâchement du validateur ni correctif produit avant rouge causal.

Rouge causal ED15767b486c : déclaration/rechargement réussis, invocation
publique de l'opération absente ;0/1/0,0.30s, validation-37i4yq7q ROUGE/nettoyé,
paquet red-v2 conservé. Raccord retenu : invoke_created_tool pour lectures de
données prouvées seulement, avec contrats effectifs et autorité du pas hôte.
Toute capacité supplémentaire reste refusée ; la déclaration n'en prête aucune.

Premier fix10cce87bda : compilation refuse l'accès au champ privé
PreparedBackend.manifest_path, l'accesseur manifest_path() existe. Aucun test
joué sur ce fix ; validation-gd3f1g9b ROUGE/nettoyé, green-v1 conservé.
Correction d'accès uniquement, aucune autorité/politique modifiée.

79efdff7e3 :0/4/0,1.04s, scope validation-qtq63bsw ROUGE/nettoyé.
Deux fixtures exigent ValueNode, qui n'est PAS déclaré snapshot_safe :
refus conservateur correct, ne pas ajouter de drapeau pour les verdir.
La recherche partagée a été invoquée/reçu acquis ; son contrôle graphe libre
échoue avant politique (description absente de la fixture). La fixture de
collision lit aussi mal le résultat direct. Corriger les fixtures vers une
vraie lecture SchemaNode ; préserver toutes les assertions de frontières.
Ajouter le coin collision de nom après déclaration dans un pas déjà ouvert.

Rouge discriminant de collision tardive f51871596a :0/1/0,0.73s,
validation-vrwjlnng ROUGE/nettoyé. Un pas déjà ouvert prend l'opération
invoke_created_tool nouvellement déclarée par son origine pour la façade hôte,
car il ne consulte que les noms initiaux. Corriger la réservation du nom depuis
le catalogue courant, conserver l'opération d'origine et son contrat ; pas de
changement d'autorité/domaine/capacités, pas de relâchement snapshot_safe.

4646bb7634 :1/3/0,1.33s, validation-yp8x23q8 ROUGE/nettoyé.
Collision tardive verte. Deux assertions ignorent le suffixe Metadata qui
conserve le vrai reçu ; contrôler son identité/opération/run puis la valeur,
ne pas supprimer la métadonnée produit. Le contrôle graphe libre vise une entité
inconnue, donc refuse AVANT politique ; créer d'abord une cible valide avec
les outils déjà autorisés. Fixes de témoins seulement, runtime inchangé.

c1de5a9543 :3/1/0,1.01s, validation-csh0tw_0 ROUGE/nettoyé.
Invocation, autorité, collisions et révocation vertes. Dernier arrêt dans
la fixture de préparation : JSON de DeclareEntityNode suréchappé. Passer ce
schéma en paramètre json du graphe, sans assouplir le parseur ni la politique.
Recherche commune/reçu déjà atteints avant cette préparation ; aucun résultat
métier ajouté. Runtime inchangé, paquet green-v4 conservé.

14d651d25d :3/1/0,1.43s, validation-gsgh9ycu ROUGE/nettoyé.
Montage du juge encore refusé : DeclareEntityNode expose result, non report,
et son paramètre est declaration. Remplacer cette préparation par les deux
fichiers JSON déclarés via la façade existante, puis soumettre au graphe libre
le gabarit partagé lui-même (pas un schéma de graphe approximatif). Runtime
inchangé. Ancien témoin create_backend_tests qui n'exige pas valid=true : dette
séparée consignée, pas une preuve d'exécution transférée à ce cas.

5aa9ec5419 :33/0/0 ciblés, dont recherche déclarée réelle et refus du MÊME
gabarit partagé sous graphe libre, puis arrêt F9 sur ticket nouvellement
consigné (Famille qualification invalide : seuls moteur/produit admis).
validation-c51xnhy1 ROUGE/nettoyé, green-v6 conservé. Corriger l'en-tête
uniquement ; code produit et assertions inchangés.

### Suite ED bornée : format joint et refus contextuel de read_file

Mandat Lucie/C7 du 4 décembre : deux déclencheurs indépendants, indice à l'arrivée
d'un format vérifié et retour utile si read_file texte vise un XLSX vérifié. Aucun
classement selon le but, moteur général ou comparaison de prompts dans ce lot.
[Contrat, sources et cas préparés](../../everything-declarative/04-12-2026/05-formats-joints-et-refus-de-lecture-texte.md).
Lecteur direct seulement s'il est offert/autorisé, sinon découverte de gabarit
réellement exposée ; format inconnu ou hors droits ne produit aucun outil fantôme.
Source/code_tools peut rendre du texte lossy, secours FileTools refuse le non-UTF8 :
coordination CP/documents et raccord des pièces à confirmer avant diff runtime.
Cas préparés NON JOUÉS, aucune capacité produit nouvelle revendiquée. Banc garde
parcours public/sonde ; ni Vertex ni action sur le lot visiteur.

### Réception Archi : occurrence et source autorisée, contrat avant interface

[Premier contrat et témoin préparé](../../rag3weaver-archi/04-12-2026/02-occurrence-de-piece-a-la-reception.md),
base dca5a00a0d. Correction du constat trop bref : le sélecteur Composer accepte déjà
les non-images ; TaskThread les sérialise dans images, et request_images::save refuse
le MIME non-image. La réception générique XLSX est donc manquante après le sélecteur,
pas absente du sélecteur. Aucun signal d'arrivée déduit de files/create_backend.
Occurrence liée au reçu réel/task/source autorisée/version hôte, contenu distinct
d'identité et de portée ; ne crée aucun droit d'outil. Images existantes préservées,
interface publique inchangée. Partage : Archi réception ; TTY détection ; CP lecture ;
ED action/catalogue final du tour. Protocole minimal préparé NON EXÉCUTÉ, aucun rouge
ou vert natif revendiqué ; aucune détection/politique d'outil implémentée ici.

Première étape native/browser préparée sur branche Archi séparée avant exécution :
PNG témoin puis classeur OOXML synthétique déterministe, validation par parseur
existant ; CDP renseigne le vrai input file (événement change/état Composer), vrai
send/route HTTP, interception observatrice fetch sans modifier corps/réponse.
Capture sélection/MIME/taille, corps réel, réponse, mailbox et inventaire SHA des
fichiers de tâche avant assertion d'acceptation XLSX. Admission du scheduler occupée
par fixture test-only APRÈS chargement UI : aucun agent/scout/modèle ne démarre,
aucun reçu forgé. Hôte loopback éphémère hors7991. Pas d'API ni runtime modifié.

Premier lancement a3d54c95cc : refus préparation sous-module non initialisé,
validation-259_b7qh conservé ; initialisation puis rouge harnais0/1/0,4.06s,
validation-va8uk9nq. PNG sélectionné/requête réelle acceptée, mais assertion
zéro-fabrique trop forte : chat_state sur cette base consulte llm_du_chat pour ses
métadonnées. Trois consultations toutes refusées par une closure retournant Err,
sans instance Llm ni generate/scout/fournisseur. XLSX NON ATTEINT. Compteur renommé
rejets de fabrique, suppression de cette confusion seule ; aucun runtime corrigé,
ancien rouge et JSON PNG intacts. Reprise avec répertoire de preuves distinct.

### Réception : premier rouge causal et extension des pièces, handle distinct

6e132cc1c5 :0/1/0,4.23s, validation-jhkl00b3ROUGE/nettoyé. PNG accepte70octets
identiques ; XLSX valide1387octets sélectionné/transmis exact, JSON okfalse au MIME.
Boîte XLSX gate_level seulement, pas request ni pièce conservée ; effets de contrôle
partiels avérés. Premier rouge et preuves intacts, aucun correctif de réception.
Suite matrice sur branche séparée : fichiers indépendants texte/Markdown, CSV, PDF,
DOCX/ODT, PPTX et tableurs valides, arrêt toute divergence inconnue. Les assertions
de refus commun n'équivalent pas à des réceptions réussies. Protocole et provenance
au rapport02 d'occurrence ; pas de fournisseur ni concession rejouée.

Lucie demande handle opaque de pièce liée à occurrence/tâche, réutilisable autre
tour, puis copie explicite par outil réel vers destination autorisée choisie par
agent, référence retournée et bytes exacts après close/reopen. Aucun overwrite
implicite/inter-tâche/hors racine, ni fichier de destination créé par le juge.
ED confirme que create_backend(files) ne couvre pas cette capacité et aucun verrou
sur source/copie ; OutputKeep/chemin hôte ne sont pas assimilés à un handle de pièce.
Tant que réception refusée : handle/copie/reprise/lecture NON ATTEINTS, et non pas
qualifiés par la présence d'un fichier temporaire. Pas d'API publique modifiée.

### Preuves de réception et matrice achevée, défaut non corrigé

[Rapport réception/matrice](../../rag3weaver-archi/04-12-2026/03-premiere-reception-et-matrice-des-formats.md).
Premier rouge causal6e132cc1c5 conservé : PNG accepté, XLSX valide refusé au MIME,
0/1/0,4.23s validation-jhkl00b3ROUGE/nettoyé. Matrice séparée53ef9d1234 : onze
contrôles indépendants1/0/0 sans ignoré, validation-s_hljiyjVERT/nettoyé, CONFIRMENT
le refus des TXT/MD/CSV/PDF/DOCX/ODT/PPTX/XLSM/XLS/XLSB/ODS ; pas de réception verte.
Sélections/corps/réponses et inventaires avant/après attestés, HTTP200/JSONokfalse,
gate_level seul en boîte, pas request ni fichier joint. Corpus synthétique/fixtures
projet validées, aucun format demandé omis. Ni contenu actif, modèle, scout ni paiement.
Handle/lecture/copie/reprise durable des pièces refusées NON ATTEINTS. Rapport distingue
chemin image PNG et handle opaque ; garde le critère réel de conservation par outil.
57preuves PC/4397348octets, manifeste9aa28518e4978eb63b8cd9e33cbfb6c82d94ea1583159d78ca4605aa5b5b44b0,
réhash concordant. Aucun runtime/API/type autorisé modifié, aucun dépôt/file/déploiement.

### Jalon opaque avant correction publique

[Contrat candidat et premier témoin](../../rag3weaver-archi/04-12-2026/04-reception-opaque-contrat-et-premier-temoin.md),
base1ab83f7a05 : un petit fichier opaque, référence de tâche et octets exacts, aucun
parseur. Réemploi proposé du dossier durable de tâche/mailbox ; images inchangées,
attachments distinct en proposition test seulement. Bornes et conservation non
validées à confirmer avant activation ; mixte v1 proposé refusé avant publication,
refus sans handle résoluble orphelin et récupération des staging explicités.
ED confirme aucun verrou stockage/copie ni copieur parallèle. Témoin natif publié
avant exécution : vraie route existante avec corps candidat, captures avant assertion,
puis close/reopen backend seulement si occurrence acceptée. Copie backend/import
après redémarrage restent distincts. Aucune modification runtime ou interface livrée.


Premier rouge opaque réellement exécuté sur291e27cd64 :0/1/0,2.84s,rc101,
validation-dx77asc5ROUGE/nettoyé/restes[]. Corps candidat34octets NUL/nonUTF8 transmis
à la vraie route ; HTTP200/oktrue avec request mais champ attachments ignoré, aucun
handle ni octets conservés. Fabrique/génération/scout/fournisseur0 ; arrêt sans
correction ni autre témoin natif. Contrat candidat manquant, pas régression d'une API livrée.
Fermeture/réouverture, résolution scoped, mixte, copie/import NON ATTEINTS. Rapport04
complété, capsulePC8f/194461octets manifeste571fd9bc5f542f2aa0e209f7d0bdfe87adc43e4d780b81653e794d646ed14cb9 réhash concordant.
Bornes/durée encore proposées et non activées, ED sans verrou/copieur parallèle.

### Brique de stockage privée, distincte du raccord HTTP

[Candidat et pratiques de persistance](../../rag3weaver-archi/04-12-2026/05-stockage-prive-des-occurrences.md).
Sept témoins natifs préparés avant correction, filesystem réel sous tâche, cfg(test)
sans route/outil/consommateur produit actif. Bornes de fixture seulement, aucun quota
ou TTL public. Rouge291HTTP conservé. Noms/contenus identiques distincts, scope,
interruption/corruption et close/reopen à éprouver, copie/import non assimilés.

Correction directe Lucie AVANT passe du candidat privé : destination ordinaire est
le workspace de tâche, disponible via outils de fichiers réellement autorisés,
sans backend ni copie préalable depuis stockage invisible. Candidat b0e260 historique
NON JOUÉ, recentré avant rouge sur workspace avec référence+chemin relatif ; staging
interne seulement. Témoin couvre bytes/réouverture et vrai read_file pour UTF8 selon
ses droits ; pas promesse d'un lecteur binaire lossy. Copie/import optionnels hors
réception. Aucune purge/quota public choisi, rougeHTTP291 préservé.


### Candidat privé workspace qualifié, réception publique toujours manquante

Têtebe2488a7b7d3b0981bca861f893878af557ef023 :7/0/0,2.41s, validation-at70ziogVERT/nettoyé/restes[].
[Rapport05](../../rag3weaver-archi/04-12-2026/05-stockage-prive-des-occurrences.md).
Octets directement dans le workspace et chemin relatif, pas copie préalable depuis
stockage invisible/backend. Réouverture réelle/session + vrai read_file autorisé pour
UTF8, opaque conservé exact ; deux occurrences identiques distinctes, autre tâche,
interruption avant publication, corruption, bornes de fixture/traversal/symlink.
Rouge a58(1/6/0) et harnais session8e(0/1/0) conservés, contrôle883(1/0/0) puis vert.
Candidat cfg(test) filesystem réel ; aucune route/public tool activés, rougeHTTP291
reste vrai. Copie/import OPTIONNELS hors réception. Aucun quota/purge/migration/droits
publics modifiés, ni modèle/scout/fournisseur. CapsulePC28f/149918octets,
manifestcf576a36e70a1fe4820c3288e8527b913b9754b641857a324a76e6b06b894547 réhash concordant. Pas de dépôt/intégration, ticket ouvert.

### Raccord sur branche produit de développement, avant qualification

[Rapport06](../../rag3weaver-archi/04-12-2026/06-raccord-produit-developpement-des-pieces.md).
Composant de stockage réemployé en produit, pas une seconde version de test. Générique
fermé par défaut ; hôte jetable opt-in4096/une pièce/mixte refusé. Vrai Composer→route
IDE→workspace→reçu/path→contexte du pas suivant, réouverture et vrai read_file pour
UTF8 à qualifier. Aucun import/copieur nécessaire. Négatifs configuré/désactivé et
image seule à contrôler, rouge291 préservé. Valeurs et activation de production non
choisies, aucune mise en service publique, déploiement ni file. ED prévenu des zones.


Raccord développement7efb068cd5 : vrai sélecteur PNG/XLSX/noteUTF8→route→workspace,
reçu/path→contexte réel du pas2, close/open et vrai read_file de note :1/0/0,7.99s,
validation-39kyu8glVERT/nettoyée. Pas second tour modèle/adoption revendiqué.
Complément9/1/0,17.21s, validation-wdxg3f6kROUGE/nettoyée ; arrêt demandé respecté.
Rouge HTTPopaque : oracle cherche sous dossier d'état de tâche plutôt que workspace ;
root et octets de CETTE invocation non capturés avant cleanup, donc pas de vert
inféré ni perte de pièce affirmée. Reprise justifiée = capturer workspace réel et
référence/path, comparer là puis close/open. Aucun correctif/rejeu après ce constat.
Sept contrôles stockage et refus de route verts ; F9 et filtres ACK/ancre non joués
ne sont pas transférés. Rapport06 détaille les preuves et limites, tête non qualifiée
globalement/pasdepot. CapsulePC22f/1165236octets,
manifest66ff7db0bf55c0d5f6754b2b6d9b4c0a97f75cdf67bd768b1660713a20c32456 réhash concordant. Hôte public par défaut sans activation,
valeurs de production non imposées, zéro fournisseur/7991/enqueue/déploiement.

Reprise autorisée C7 : seul oracle HTTPopaque corrigé sur branche neuve ; capture du
workspace réel/reçu/bytes avant nettoyage puis aprèsclose/open. Runtime7ef, opt-in
4096et bornes inchangés, ni nouvelle route ni fix pour verdir. ED informé de la
frontière des fichiers sur sa composition isolée. Aucun autre témoin rejoué ; anciens
rouges et discriminant IDE séparés. Pin/verdict à ajouter après le cas exact.
### Témoins locaux de la frontière ED après coordination

CP possède ReadFileNode/code_tools (aucun verrou) ; Archi réception/occurrence,
TTY reconnaissance sur octets. ED reprend uniquement format déjà vérifié + catalogue
final → indice. Module de contrat local inactif (aucun appel runtime), témoins utilisant
les vrais schémas document_views et backend_templates, filtre selected_tools existant
pour les restrictions enfant. Premier rouge à acquérir puis arrêt/diagnostic ; aucune
pièce reçue, détection, read_file, réception, Node ou contexte modèle modifiés.

### Pins avant correction locale ED de l'indice

Référence privée Archi `be2488a7b7d3b0981bca861f893878af557ef023` : handle opaque
attachment:id, scope de tâche, path relatif pieces/id/file-nom, taille et sha256 ;
résolution vérifie scope puis taille/hash. Composant cfg(test), pas une réception
HTTP livrée. La PJ est le fichier du workspace ; ni parser ni backend requis pour
sa réception ou sa conservation, import ultérieur facultatif.
Reconnaissance TTY `a25fa59add0830a1ac9fe7c1435910844e2549da`, blob
`ac06a3d070ae6a2e05fa0f50ffa9b55126fafbbf` relu sur7faafad482 : flux Read+Seek déjà
autorisé, aucun chemin ; XlsxContainer métadonnées seulement ou Unknown(reason),
256KiB lus/128read-seek/256entrées/64KiB XML proposés. Aucun verdict sur cellules,
aucun gonflement ni repli parseur. ED ne copie et n'appelle pas cette sonde.

La couture locale sera remplacée par une fonction pure sans hook réception/read_file.
Entrées empruntées, non désérialisables : référence validée et version observée,
format reconnu, catalogue final et éventuelle liaison de lecture déjà autorisée
pour cette occurrence/version. Aucune inférence de chemin/backend depuis un enum.
L'action doit encore correspondre exactement au schéma offert ; retrait ou changement
invalide l'ancienne liaison. Découverte seule signifie capacité éventuelle, pas lecteur
appelable ni import imposé. Inconnu/texte/CSV : aucun indice XLSX.
Rouge historique5af0/1/0 et preuves8f3 restent intacts ; les contrôles ci-après sont
locaux, sans faux ingress, modèle, service, disque, nouveau droit ou dépôt.

### Composition et accord du point de génération pour le premier indice d'arrivée

Composition ED de développement `d86658789343003428d0f69c58e04014b9bfa1aa` :
réception7ef + oracle3aa + indice3bf + TTY22cc qualifié/f610. Seul conflit MD résolu
en conservant les deux appendices. Archi confirme la lecture des ascendances et
l'ownership ED de la couture au plus près de generate, options finales tools ET
ToolChoice (None ou Function compris), même chemin pour retry, avis éphémère.
Aucun diff Agent/chat/store avant premier témoin. Une résolution Store readonly
réemployant la validation unique reste à proposer/revoir avant correctif ; open
mutant ne devra pas être employé pour lire une occurrence absente.

Le témoin à publier reçoit une pièce réelle par post_to_teammate sur hôte privé
opt-in, capture les turns/GenOptions d'un vrai tour CallbackLlm avant assertion,
puis s'arrête explicitement (pas de fournisseur). Le juge vérifie les octets via
le Store existant et la vraie sonde TTY pour distinguer source/probe/contexte.
Le prochain rouge attendu est l'absence d'indice, pas un ancien rouge HTTP réassigné.
Contrôles texte et catalogue révoqué restent à jouer ensuite seulement si la règle
d'arrêt au premier rouge l'autorise. CP ReadFileNode/FileSource restent intacts.

### Reprise du seul snapshot ToolDef

Refus de compilation ae73 conservé, diagnostic d68bcb9e3d. Correction limitée au
snapshot : champs name/description/parameters capturés explicitement, sans derive
sur ToolDef ni changement du juge. Même exact à jouer sur nouveau SHA ; premier
rouge fonctionnel à diagnostiquer, pas de correction du hook ou de modèle réel.

### Reprise ciblée du payload d'arrivée

Diagnostic c886 conservé : seule clé data remplacée par data_base64 selon incoming,
juge inchangé. C7 autorise la poursuite des seuls défauts de montage prouvés/locaux,
après conservation/diagnostic ; arrêt sur première divergence produit ou cause inconnue.
Aucun hook d'indice, réception, lecture ou parseur modifié par cette correction.

### Application après revue Archi du Store readonly

Accord Archi borné sur patch documentaire0ce49d1f4d contre Store f275 inchangé :
application exacte sur branche de hook séparée, même résolution scope/handle/version,
aucune création par open_readonly, ReadOnlyStore sans mutateurs. Rouge fonctionnel
f275 et captures9beaf1441e conservés. Le raccord reste parent/pas, hôte privé opt-in,
GenOptions.tools/ToolChoice finaux, avis éphémère, sans réception/read_file nouveaux.
TTY lecteur en cours non importé ; seules découverte réellement offerte et données
reconnues par probe22cc peuvent alimenter l'avis. Contrôles readonly puis vrai tour,
texte et choix/retrait requis avant toute qualification ; arrêt premier nouveau rouge produit.

### Premier passage du hook et défaut de montage d'adaptateur

fcd0c0f465 : Store10/0/0 +vrai XLSX1/0/0 (indice visible) +texte trompeur1/0/0
(sans indice). Puis options0/1/0, avant adaptateur : fixture sans dossier tâche,
Store::open ne peut canonicalize files.dir. Refus/diagnostic conservés dans
arrival-hint-hook-20261204-qual-v1 ; correction strictement locale de trois fixtures
avant Store::open d'écriture, pas de création ajoutée au runtime readonly ni oracle
assoupli. Poursuite autorisée des montages prouvés ; arrêt prochain rouge produit.

### Suite ciblée de provenance du catalogue Agent

Rouge réel c020/ccbc conservé. ED reprend seulement Agent.rs et un module privé de
contrôles : registre explicite distinct du catalogue dynamique, remplacement/retrait
et garde inchangés. Entrées recensées : with_gen_options, with_postures, with_messaging ;
le commentaire with_tool_def est périmé. Copie d'options dynamiques ne doit pas créer
un ajout permanent. L'indice et son filtre ne sont pas modifiés pour masquer le défaut.
Point partagé Agent déjà attribué à ED/accord94b4 ; Archi à recouper sur ce delta précis.
TTY garde lecteur/enregistrement/dispatch distincts. Témoins publiés avant correctif ;
pas de paid/déploiement/file. Qualification prévue sur tête figée : révocation,
remplacement et ajout explicite, puis texte et vrai XLSX, régressions Agent.

### Rouge de remplacement avant correction de provenance

70901119f0 publié puis contrôle CPU de vraie génération0/1/0 : replacement offert
avec initial retiré encore présent ; même cause ajoutes quec020, refus de garde
conservé. Diagnostic sauvegardé avant correction. Chemin Agent.rs attribué à ED
avec Archi94b4, aucun patch concurrent signalé ; correctif ne touche ni Scope,
ni garde, ni metering, ni indice, ni registre lecteur TTY. Apports explicites suivis
séparément ; noms connus du catalogue dynamique ne deviennent pas permanents par
copie de GenOptions. Contrôles de provenance/ajouts et régressions avant dépôt interdit.

### Reprise ED — composition arrivée/lecteur du 4 décembre

Union 734b9ae120 (afb68ac644 + lecteur TTY d5072c1099), source propre reprise sur PC. Archi sans commande/édition active au dernier relevé ; TTY qualifie sa matrice séparée, ses sources ne sont pas modifiées ici. Le worker manque au target ED et doit être bâti depuis la source épinglée. Nouveau témoin arrival_reader_journey : réception réelle puis action de l'indice, exécution réelle et cellule rendue depuis sa réponse, refus hors source. Le modèle scripté ne reçoit aucun attendu métier. Écart source confirmé : direct=None et describe_document uniquement, donc pas de liaison read_document ; rouge requis avant correction. Aucun fournisseur, service ou dépôt en file.

Premier préflight de reprise 15ff77e0ab : worker docparse compilé (rc0, 5.54s), puis refus de garde Cargo AVANT compilation du témoin : sous-module codeparsers non initialisé. Scope validation-9y90dknh ROUGE/nettoyé ; journaux privés arrival-reader-20261204-red-v1 conservés. Ce n'est pas le rouge fonctionnel attendu. Correction limitée au checkout du gitlink exact avant nouvelle passe ; aucun changement produit.

Montage red-v2 : compilation du témoin refusée E0425, Cleanup nomme DaemonHost sans import dans le module frère. Correction strictement locale : import du type, juge inchangé. Log intégral conservé avant correction ; aucun rouge fonctionnel ni vert produit déduit.

Rouge fonctionnel exact 0d0bdedcc2/red-v3 : 0/1/0, 0.83s, scope ROUGE101/restes[]/nettoyé. journey.json conserve le reçu XLSX, l'offre réelle read_document et l'action backend_templates. Le modèle scripté s'arrête avant appel de lecture ; aucun attendu injecté. Correction bornée prévue : transmettre la source d'appel existante à ArrivalAdvice, vérifier les octets/version par ByteRead avant liaison, comparer le contrat intrinsèque (avec seul paramètre search optionnel de l'enveloppe Agent), puis accepter read_document dans le producteur. Aucun changement de lecteur, de source ou de garde.

6094d03f51/green-v1 : même témoin 1/0/0, 1.15s, vraie réponse read_document contenant attachment-witness-only/Cell Synthetic row0 col0 et refus ../outside. Scope VERT0/nettoyé. Complément de juge avant qualification finale : attendre aussi la publication réelle de la réponse assistant et composer le fil hôte public ; contrôler None/Function/retrait/collision/contrat remplacé/source différente. Ancien contrôle d'arrivée adapté à l'offre désormais munie du lecteur, texte inchangé. Aucun runtime lecteur modifié.

### Reprise Banc HD de la réception XLSX après pause

Pin125f672f325607de11d4fad8c312c9045b4a1f74/rapportEDefcfebd733 relus.
WTPCneufbanc/04-12-2026-arrival-reader-hd,branchecodex/banc-arrival-reader-hd-04dec.
Témoinnavigateur séparé : sélecteurréelXLSX→requêtereçue→indice réellementfourni
àl'agent→read_document réel→valeur/Cellvisible dansfil. Doubleslocauxuniquement,
récepteuropt-in4096/unePJ,workerfrère construitdepuispin,port0hors7991.
CaptureHDspécifiqueautémoin (ancienNavplafond1600),aucunrécepteur/lecteurchangé,
film/tracesmêmesurrouge,arrêtpremiernouveaurouge. Pasdepayant/ADC/dépôt/pose.

## 4 décembre — réception XLSX et lecture HD sur composition ED

Rapport `../04-12-2026/35-piece-xlsx-indice-lecture-fil-hd.md` : base ED125f672f, témoin2cf0dc7274, 1/0/0 en24,92s. Réception réelle, indice du tour, read_document réel et cellule visible dans export1080p acquis sur petit XLSX synthétique privé opt-in. Film13 conservé dans démos/2026-12-04 sur PC. Ni stock concession complet ni modèle réel. Limites explicites : requête UI signée agent ; double sans step_done, trois pas répétés, clôture non qualifiée. Arrêt technique rejoint sans reste. Aucun paiement/rejeu pour ces limites ; preuves et suite ciblée au rapport35.

## 4 décembre — suite fin de tour XLSX

Rapport36 `../04-12-2026/36-cellule-xlsx-et-fin-de-tour-utilisateur.md` : TTY4a3/5b9 pertinent sans import de matrice. Rouge causal61eef (trois pas), puis doublef99ff répond avec les segments réels et propose un seul step_done. Entrée utilisateur par titre local, cellule réelle et fin réussie dans boîte, conclusion visible sans répétition dans film14HD. Test natif encore0/1/0 : dernière assertion cherche littéralement step_done au lieu de sa conclusion rendue ; arrêt au premier nouveau rouge, sans corriger/rejouer. Films/reçus des deux passes conservés, aucune dépense. Limites et prochaine correction du seul oracle au rapport36.

## 4 décembre — oracle de conclusion vérifié sans rejeu

Rapport37 `../04-12-2026/37-conclusion-xlsx-verifiee-hors-ligne.md` : seule assertion de libellé technique remplacée par la séquence réelle du résumé de conclusion. Huit contrôles Python/rc0 sur terminal-proof conservé : positif, conclusion absente malgré clôture acceptée, nom technique seul, clôture séparée, ended absent, succeeded:false, arrêt de sûreté et autre tâche. Film14 et verdict natif rouge inchangés, intégrité recoupée. Rust non recompilé/non rejoué ; pas de modèle, navigateur, runtime ou mise en file. Limite innerText versus sélecteur DOM explicitée au rapport.
