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

## Diagnostic runtime hors ligne du premier rouge shorttmp

[Rapport Archi17](../../rag3weaver-archi/03-12-2026/17-premier-rouge-concession-sortie-json-et-delai.md), source699c0be587/runtimef6d. Sortie effective8192/8192, provider_finish length/MaxTokens à l'itération10, write call_0adc3d3d2bd441df8da75550 inachevé6927octets, EOFcol6927. Arguments inchangés depuis Finish assemblé jusqu'au chat, SHA7fb0eff46e1ef0d5c1057f9eec5605e4f2c2d6b5adc13133a3b80c8751feadc9 ; raw est un snapshot Agent, pas des trames SSE, ces dernières manquent pour valider totalement l'assemblage. Délai déclaré120s du contrôleur racine, pas d'enfant attesté : dernier appel engagé avant échéance dure98.155s, puis admission suivante refusée ; premier run200082ms ne signifie pas seuil200s ou annulation à120. Pas2/3 échouent sans nouveau LlmCall/charge.

Suite justifiée : témoins SSE gratuits complet/incomplet+length, classification de sortie tronquée sans mutation/réparation JSON, et refus terminal du Scope expiré sans remise à zéro avant nouveau pas. Contrôles spécifiés NON joués ; aucun provider/rejeu/build/test/seuil/file modifié. Dérivé PC `archi-concession-first-offline-20261203/diagnostic.json`, SHAe8fee3448bfc1a8d132c064065c0061243f4fd6d03c4cc58b2162b9f5a77e898. Snapshot actual-evidence180s distinct de la preuve finale persistée ; film/verdict/coût Banc conservés.

## Contrôles gratuits du diagnostic — avant exécution

Branche `cx-archi-concession-stream-controls-03dec-r1`, WT PC `~/git_workspaces/archi/03-12-2026-concession-stream-controls`, base2f9. Nouveaux modules cfg(test) : `openai_llm/concession_stream_controls.rs` (vrai read_sse, paquets unitaires/Unicode puis BackendTools et vrai graphe write) et `usage_ledger/delegation/concession_scope_controls.rs` (admission expirée sans callback/réserve, frontière120s, appel Callback déjà admis finissant après expiration puis nouvelle admission refusée). Fixture texte exacte de l'argument tronqué conservée SHA7fb0eff46e1ef0d5c1057f9eec5605e4f2c2d6b5adc13133a3b80c8751feadc9 ; Python jamais exécuté. Publication avant poste CPU. Les trames synthétiques ne sont pas la reconstitution de l'échange historique. Aucun seuil/reset/fournisseur/rejeu concession/file modifié ; le cas négatif doit conserver son refus JSON, distinct d'une annulation physique.

Premier passage3afa385e67 conservé : 4/1/0 en1.32s, `validation-6gv0_rs8` ROUGE/nettoyé. Assemblage positif atteint le vrai nœud mais son montage Backend nu manque l'hôte de l'atelier ; résultat explicite « ce dépôt n'est pas ouvert par un hôte ». Aucun changement de parser/assembleur/garde : montage corrigé par un vrai DaemonHost privé avec session, fermeture RAII ; cfg aligné daemon/unix. Le cas length incomplet conserve EOFcol6927 et zéro fichier ; les trois contrôles Scope passent.

0b7dd6776a : 5/0/0 en2.70s, `validation-0grsjpcv` VERT/nettoyé. Vrai hôte/session présents, flux complet écrit les octets attendus, incomplet length conserve EOF et zéro fichier ; Scope expiré refuse sans callback/réserve, Callback déjà admis finit après expiration puis nouvelle admission refusée. Contrôle supplémentaire publié : JSON d'appel COMPLET avec finish length reste validable, pour éviter de confondre limite de sortie, invalidité des arguments et annulation. Aucun changement de runtime ; qualification finale/régressions/features à venir.

## Contrôles gratuits qualifiés

Source **90de893bdfd6385cde67f51b92d92e5c9607504a**, **35/0/0 en3.60s +F9exact9/9**, `validation-1iu354k_` VERT/nettoyé/restes[]. [Rapport Archi18](../../rag3weaver-archi/03-12-2026/18-controles-sse-et-scope-du-premier-rouge.md). Vrai read_sse→BackendTools→hôte/graphewrite : complet écrit, incomplet length conserve EOFcol6927/zéro fichier ; complet length reste accepté, donc pas de rejet global de length. Scope120s expiré refuse toute nouvelle génération avant Callback/réserve ; Callback déjà admis finit après expiration après libération explicite, puis nouvelle admission refusée. Distinction admission/annulation physique conservée, aucune nouvelle garantie SDK/effet tardif. Premier rouge3afa4/1 de montage sans hôte conservé ; pas de correction de logique runtime ni fournisseur/rejeu/seuil/reset/file. Six nouveaux juges,29régressions. Preuves PC `archi-concession-stream-controls-proofs-v1`, manifest `d83fd6130176c4b93dac380192f14e191c9d6422c6b13b5b4c459e7f7cba7eae`. Rouge historique et verdict métier NONQUALIFIÉ Banc inchangés ; suites classification de sortie tronquée/arrêt terminal du controller restent à implémenter séparément.
