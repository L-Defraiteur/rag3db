# B2 : contrat indépendant de délégation et budget hérité

- **État** : en cours — raccord admission qualifié, parcours gardé et bornes physiques/durables ouverts
- **Famille** : produit
- **Gravité** : blocage de la qualification réelle de l'équipe ; coût enfant non attribué au plafond parent
- **Atteignable en service** : oui pour AgentTurnNode ; les bornes B2 ne sont pas encore raccordées
- **Touche rag3weaver** : oui, usage_ledger et contrat de délégation
- **Pour** : archi ; interface et preuve à transmettre au banc
- **Signalé par** : Lucie, reprise du 2 décembre, partie indépendante autorisée pendant l'attente du lot FD

## Périmètre et parent

Parent ouvert : 2026-11-16-delegate-l-equipier-delegue.md. Rapport archi01 du
2 décembre, section En cours : B2 (profondeur1, max_usd, timeout_s). Les ajouts
récents du banc au parent restent sur sa branche ; ne pas les écraser avec la
version antérieure de master. Le minimum IDE à deux agents094d72380d est une
preuve scriptée, pas une preuve de bornes ni de modèle réel.

Contrat et recette : ../02-12-2026/04-b2-contrat-independant.md.
Travail autorisé : une primitive de contexte parent/enfant et des réservations
synthétiques sur le vrai Ledger privé, rouge avant correctif, sans provider réel.
Aucun adaptateur, endpoint public ou parcours du banc n'est modifié dans ce lot.

## Primitives à composer

Caller conserve agent/session/run. Chaque réservation déléguée garde en plus
ses ancestor_runs explicites : un coût est écrit une seule fois ; il entre dans
le budget de son run et de ses ancêtres de la même session. Prix, Tokens,
réservation et règlement restent ceux du Ledger. Verrou de délégation puis
verrou mensuel : admission et append atomiques, y compris au changement de mois.
Un montant ou état inconnu refuse l'admission plutôt que compter zéro.

Les réponses sans usage gardent leur réservation. Pour ce plafond de ressources,
les appels privés comptent au tarif ; un run coupé ne récupère pas son budget
par le seul abandon de son processus. Le reste du reporting du Ledger garde ses
règles actuelles ; ne pas modifier silencieusement les factures générales.

## Dépendances d'intégration

B1 est intégré40349ae6/PR1152. FD4e634b1 est en file witness-hosts-close-2 : le
conserver figé ; attendre son atterrissage pour la qualification des suites de
l'hôte complet. ed-daily-cap est encore en file ; le plafond journalier global
ne sera pas revendiqué ici. Aucun lot en file n'est rejoué ou réordonné.
Raccordement AgentTurnNode/agent_adapters, propagation au vrai MeteredLlm,
annulation/timeout physique, flux IDE et attribution réelle restent à qualifier
séparément. Aucun vert de cette primitive n'autorise le parcours provider réel.

## Critères de fin de cette partie

Contrat publié, témoins synthétiques discriminants vus rouges sur SHA poussé,
implémentation puis verts sur SHA poussé ; lecture/régression du Ledger existant,
configuration sans-feature et daemon qualifiées ; preuves hors WT conservées.
Interface et limites exactes transmises au banc. Ticket parent et raccordement
réel restent ouverts ; ce fils ne ferme pas B2 entier.

## Baseline publiée avant témoins

Module initial sans raccordement : le contexte existe en mémoire, reserve passe
encore au Ledger ordinaire et spending ne compte que le run propre. Ni admission
héritée ni filiation durable ni bornes de profondeur/échéance ne sont implémentées.
Quatorze fonctions synthétiques sont écrites et publiées avant exécution ; on
attend des refus manquants et des coûts parent absents, pas des erreurs de build.
Aucun provider/adaptateur ne peut accéder à cette baseline non qualifiée.

Deux discriminants ajoutés avant toute exécution : monnaie autre que USD sans
conversion implicite ; ligne longue qui serait tronquée par append ordinaire.
Total16 fonctions publiées, aucune jouée à cette étape.

## Rouge acquis avant implémentation

Source d3783fa1e2b5b1e2358a76e523c45ff92d6b43a5, arbre propre,16 fonctions :
2 succès (compatibilité ordinaire et séparation des sessions/runs),14 échecs
fonctionnels,0 ignoré,0.01s de tests ; aucune erreur de compilation. Les refus
manquent, la filiation durable est absente, parent voit0, deux enfants passent
ensemble. Portée validation-tjy4gae7, journal archi-b2-d378-baseline.log conservé
PC et tablette avant correctif ; SHA256
f82f77c3bb0d41757c95e803bd7a9d5d4ec4d2c92863d30d682a43820ac34a23.
Copie tablette : ~/.cache/rag3weaver-build/archi-b2-independent-proofs-v1/.
Target repris par la garde commune depuis le WT FD quiescent ; aucun partage ni
purge manuelle. Anciennes preuves FD et branche4e634b1 intactes.

## Implémentation préparée après rouge

Scope valide identités/limites, porte une échéance héritée et une chaîne de
plafonds immuable. reserve prend le verrou stable de délégation puis celui du
mois, compte les calls du Ledger par run/session/ancestor_runs sur tous les mois,
vérifie chaque plafond et append une seule réservation. ancestor_runs est
optionnel/vide pour les anciennes lignes ; settle le conserve par clone.
Materialization partagée avec Ledger.calls ; lecteur strict séparé pour le budget
(les lectures ordinaires gardent leur tolérance). Montants privés au tarif,
bornes ouvertes conservées même après abandon ; aucune identité tronquée.
check_locked et MeteredLlm/adapters restent inchangés. Les16 témoins sont inchangés.

## Contre-exemple de cohérence à verrouiller avant qualification finale

La lecture stricte valide chaque ligne, mais ne compare pas encore l'identité
entre réserve et règlement. Un règlement JSON valide qui perd ancestor_runs ou
change son caller peut faire disparaître le coût du parent ; un id réservé deux
fois ou un règlement sans réserve reste également ambigu. Les writers actuels
clonent correctement la ligne, mais le contrat « état inconnu refuse » exige que
le lecteur ne transforme pas ces incohérences en budget disponible.
Deux témoins supplémentaires sont publiés avant essai contre le codeb19d inchangé.
Aucun provider ni adaptateur réel ; ces lignes sont fabriquées dans le seul
registre synthétique du test. Le 40/40 précédent reste acquis et borné à ses cas.

Contre-exemples vus rouges surca4a652b6ce6c27155477511f75de83949583333 :
2 échecs exacts/0 succès/0 ignoré,0.00s ; journal SHA256
06e8ec299887453fe104943bcac8ff333f74492f66e0b48e9cbe028d46072d35
copié/réhashé PC+tablette avant correction. Portée validation-cazonw7c.
Correctif : le lecteur de budget exige une réserve unique antérieure et un
règlement de même identité (caller/ancêtres/modèle/provider/jour/free/batch/PID
et début). Usage et instant de règlement peuvent changer ; la filiation non.
Les18 témoins restent inchangés. La matérialisation ordinaire ne change pas.

## Qualification indépendante acquise, intégration non revendiquée

Source ef64dae3dd84ca81d297cefe6424559f34871335 :42/42 (18B2+24régressions),
0 échec/ignoré,0.21s, scope validation-3qq0o3ca VERT0/restes[]/nettoyétrue.
Contrôles check --tests sans features et daemon :0 sur le même SHA.
Rapport05 publie l'interface et l'exemple synthétique, les limites de raccordement
et les preuves. Archive23 entrées+manifest, PC/tablette réhash0écart :
bf42ae80bc0d1098742b3d9bff791a0d4f35ea43d6ea288593ef014eda058ea2.
Le parent et ce ticket restent ouverts pour l'intégration dépendante ; aucun
chemin réel n'est réputé employer les scopes, aucun provider n'a été appelé.

## Raccord runtime autorisé le 3 décembre, après FD intégré

FD554dfab1a0/PR1221 vérifié ancêtre master ; Codeparsers a accusé réception.
WT neuf03-12-2026-b2-runtime, branchecx-archi-b2-runtime-03dec-r1, base554dfab1a0.
Le noyau indépendant est repris sans conflit sur daily_cap intégré, ancien lot conservé.
Banc garde ses fixtures49e85/5560 ; archi porte le runtime, sans provider réel.

Contrat de raccord : un Scope de contrôleur entre dans le run, capturé par la
fabrique d'adaptateurs et transmis explicitement aux enfants ; l'argument session
ou limits du modèle ne fournit jamais l'identité parent. Le Scope courant remplace
la réserve ordinaire du MeteredLlm unique, avec max_tokens complet sous borne B2.
Les enfants publient leur run et la filiation au parent, les réservations et les
règlements gardent la même identité ; refus avant callback en cas de plafond,
délai expiré, profondeur interdite ou élargissement. Le contrôleur d'équipier lira
une politique déclarative optionnelle delegation (argent et durée explicites,
profondeur1 par défaut), une seule autorité pour les pas d'un lancement.
Les anciens chemins sans politique restent compatibles ; une délégation bornée
sans autorité parent sera refusée, pas promue racine depuis les ports du graphe.
Témoins de raccord à publier avant correction, puis rouge conservé. Annulation
physique d'un fournisseur silencieux et reprise après redémarrage ne seront pas
inférées des seuls contrôles d'admission : preuve séparée requise avant modèle réel.

### Rouge de raccord MeteredLlm avant correction

Source7fe5c950c2 :4 échecs fonctionnels/0 succès/0 ignoré en0.01s ;
portée validation-3_pdmie9 ROUGE101/restes[]/nettoyétrue. Les échecs portent
sur filiation absente, plafond/délai non appliqués et borne sortie affaiblie
par l'historique. Journal archi-b2-runtime-7fe5-red.log conservé PC/local.
Les trois témoins du vrai AgentTurnNode sont publiés498b87905f avant essai ;
ils distinguent identité+coût, refus de cap avant callback et profondeur/élargissement.

### Rouge du vrai AgentTurnNode avant raccord de l'adaptateur

Source498b87905f :3 échecs fonctionnels/0 succès/0 ignoré,1.68s ; portée
validation-vp8idezv ROUGE101/restes[]/nettoyétrue. Les callbacks s'exécutent
malgré cap0/profondeur0/élargissement ; l'identité enfant/filiation manquent.
Journal archi-b2-runtime-498b-node-red.log copié PC/local avant raccord.

### Harnais rectifié et rouge fonctionnel acquis avant son report

Correction de compte :498b a2 échecs fonctionnels (cap0/profondeur0) et1
JSON invalide avant le nœud (identité). L'élargissement n'était pas atteint.
3bd7 après raccord a55verts/2rouges de harnais, sans régression registre.
La branche indépendante cx-archi-b2-red-fixture-03dec-r1, source0523f8bf7f,
dérivée498b SANS raccord, corrige exclusivement les clés JSON citées. Elle a
ensuite3 échecs fonctionnels/0 succès/0 ignoré en0.66s, portée
validation-zqv2hwgi ROUGE101/restes[]/nettoyétrue ; le cas identité va bien
jusqu'au callback puis refuse la filiation absente. Journal
archi-b2-runtime-valid-fixture-red.log conservé PC/local avant report du
même fichier de témoins sur la source raccordée. Aucun ancien rouge effacé.

### Raccord admission qualifié et transmis au Banc

Code130444de4b8b41e92fd75fafa2b6c0fffec62368 :57/0/0,4.42s,
validation-c_dx4acm VERT0/restes[]/nettoyétrue ; sansfeatures et native/daemon
check--tests rc0. Rapport ../03-12-2026/01-b2-raccord-admission.md : interface,
preuves49 fichiers/2hôtes, correction du compte de rouges, limites et Reprendre.
Banc a reçu la source et le hook teammate.delegation. Ticket et parent restent
ouverts pour parcours gardé, corrélation parent/enfant, arrêt physique silencieux
et reprise durable ; aucun modèle réel ni B2 complet revendiqué.

## Rouge du parcours gardé : l'auxiliaire perd le contrôleur sur le fil scout

Banc6694a586ca : A17 obtenu mais qualification ROUGE ;12 lignes/6 paires,
parent3 et analyste2 correctement attribués, auxiliaire1 caller.agent/session/run
vides. Rapport Banc03-12/02 publié516c2383a6 et trace originale conservés ;
aucun acteur injecté, aucun rejeu identique, aucun provider réel.

Diagnostic source : at_turn_start appelle scout_llm sur le fil du contrôleur,
puis exécute le graphe dans un nouveau thread (turn_start.rs). Le modèle de
service y est un Arc transmis, mais le Scope thread-local n'y entre pas ; les
nœuds peuvent aussi traverser les fils du dataflow. La position avant les appels
principaux ne signifie pas que la tâche n'existe pas : at_turn_start se trouve
DANS teammate_loop, après émission de son Scope racine.

Correction à prouver : lier l'autorité du contrôleur au modèle auxiliaire à sa
construction, la réinstaller lexicalement autour de sa génération où qu'elle
soit exécutée ; même identité et échéance, aucun nouvel acteur/racine, aucun
compteur supplémentaire. La réserve unique reste celle du Metered existant.
Deux témoins CPU de traversée de fil sont publiés avant implémentation du lien.
Le parcours complet sera rejoué par Banc sur un nouveau couple exact après
qualification ciblée ; ses assertions et ses gardes restent intactes.

### Rouge CPU auxiliaire avant liaison du Scope

Sourceb543402612 :2 échecs fonctionnels/0 succès/0 ignoré,0.00s : filiation
contrôleur perdue et callback cap0 exécuté sur autre fil. Portée
validation-bkzpvnsv ROUGE101/restes[]/nettoyétrue ; journal
archi-b2-aux-b543-red.log copié deux hôtes avant implémentation.

### Fix auxiliaire qualifié et livré à Banc

Sourcee80c6314ee75dee23032fb491e20fad9e6cc20b9 :2/0/0CPU puis62/0/0
régressions24.36s (registre/adaptateur/model_roles scout), portées
validation-lyqb8_80 et validation-dogvhwli VERT0/restes[]/nettoyétrue.
Scope.bind_model transporte l'autorité exacte autour de generate ; scout_llm
lie le service avant son passage au thread/graphe. Aucun nouveau compteur,
acteur ou Scope racine. Preuves26 fichiers/2hôtes, manifeste
491898ccd941c2bf52ba36896f6f77c429d3098a531cd197e84545b0eced0765.
Rapport03-12/01 complété ; Banc a reçu le SHA qualifié pour son nouveau couple.
Le rouge IDE6694 reste conservé, aucun vert complet ou modèle réel déduit ici.

## Bilan final du parcours gardé sur doubles

Banc a publié52e2e8eea5, source exécutéeb56ef59dc5 :13/0/0,34.84s,
validation-n1tgw7tv VERT0/restes[]/nettoyétrue, scout sans erreur, journaux
agent durables2cas et aucun agent pending. A17 obtenu ; refus enfant0 avant
HTTP/réserve enfant et retour lisible au parent.619preuves deuxhôtes selon
Banc, manifestee3620736eb583dba778c7a3321755025530dd1df4d1b010dcb9ea51fc3466b3.
Rapport03-12/01 complété avec référence au rapport Banc et limites : étape
sur doubles acquise, pas de provider réel, de F9/dépôt couple ou d'intégration
B2 déduits. Ticket et parent restent ouverts pour les suites distinctes.
