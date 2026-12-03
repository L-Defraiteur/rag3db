# Réserve refusée, poids fixe et découverte des lecteurs

## Résultat et correction de l'explication initiale

Analyse GRATUITE des captures du deuxième essai, aucun fournisseur, aucune
écriture Ledger, aucun troisième essai. Calcul natif5cf497947a : **1/0/0,0.02s**,
validation-70hhnrtf VERT/restes[]/nettoyétrue. Les5bornes orchestrateur acceptées
recalculées correspondent EXACTEMENT aux5réservations historiques ; l'entrée
refusée est calculée ensuite avec la même fonction réelle input_bound.

Correction du rapport01 : il était trop fort d'écrire que la réserve refusée
excédait le reste FINAL. Elle dépassait la marge AU MOMENT du refus, pendant
qu'un scout était encore réservé. Après son règlement, le même montant aurait
tenu arithmétiquement. Cette correction ne change ni les factures, ni le rouge,
ni les fichiers historiques ; elle n'autorise aucun rejeu ou abandon de réserve.

## Reconstitution au moment exact du refus

Fenêtre UTC03décembre23:15:24.133734–24.145 (capture de l'entrée puis ended).
Aucune transaction Ledger dans cette fenêtre. Le Ledger matérialisé avant
l'entrée donne :

| Élément | USD |
| --- | ---: |
| Règlements déjà terminés | 0.05541870 |
| Scout2 encore réservé | 0.00561090 |
| Total compté à ce moment | 0.06102960 |
| Réserve du prochain appel | 0.04050750 |
| Total projeté | **0.10153710** |
| Plafond mensuel inchangé | 0.10000000 |
| Excès | **0.00153710** |

Le deuxième scout avait réservé input2319/output4096 ; il règle à23:15:34.708UTC
input248/output1741 pour0.00216360USD. Sa réserve reste légitimement immobilisée
jusqu'au settle, même si at_turn_start avait cessé d'attendre sa réponse à20s.
Aucune annulation physique ni restitution anticipée n'est déduite du timeout.

Après ce règlement, total0.05758230,réserves0 ; avec la même réserve projetée,
0.09808980 aurait tenu. C'est uniquement une comparaison arithmétique, pas une
reprise du Scope terminé, une permission de recontacter le fournisseur ou une
preuve de résultat métier. Le message arrondi «0.06spent/0.04atmost/cap0.10» masque
les millimes ; le refus est local au Ledger, pas un quota distant Vertex.

Les5appels orchestrateur coûtent0.00992202USD ; les2appels small0.00392910USD,
soit0.01385112USD inchangé. Attribution des rôles par les5IDs de réservations
calibrés, les2bornes2048/4096 restantes et la chronologie ; le Ledger ne possède
pas un champ rôle. Son caller reste la même racine agent:concession-49c9ba,
run team-1a23e3060f9-13. Le scout n'est pas un inspecteur délégué.

## Ce que réserve réellement la garde

input_bound additionne les longueurs UTF-8 du Debug Rust des Turn, des ToolDef
et de response_format. Ce sont des OCTETS employés comme borne supérieure de
tokens, pas les tokens du tokenizer ou la future facture. Sous Scope B2, la
sortie est le max_tokens entier8192, sans réduction par les sorties observées.

| Composante de l'entrée refusée | Unités de borne | Coût borne USD |
| --- | ---: | ---: |
| Catalogue41outils (Debug) | 62201 | 0.01866030 |
| Tour système (Debug) | 12156 | 0.00364680 |
| Premier user enveloppé + séparateurs/None | 1327 | 0.00039810 |
| Historique ajouté après la première entrée | 26573 | 0.00797190 |
| Total entrée | **102257** | **0.03067710** |
| Sortie8192 | 8192 | 0.00983040 |
| Réserve complète | — | **0.04050750** |

Le préfixe initial complet vaut75684unités, **74.01% de l'entrée finale**.
Catalogue et deux premiers tours sont identiques dans les6captures orchestrateur.
Le catalogue capturé en JSON compact fait51605octets ; le texte système11978.
Ce JSON compact n'est PAS une capture du corps HTTP exact et ne remplace pas
la borne en vigueur. Aucune réduction d'input_bound ou de max_tokens appliquée.
Le cache réel réduit des factures ; il n'est pas garanti pour réserver le suivant.

15outils répètent exactement le schéma view de738octets JSON ;10332octets
répétés après une copie. Cela décrit un poids fixe, pas15capacités superflues.
On ne supprime ni filtres ni règles d'autorité, et on ne suppose pas des références
JSONpartagées acceptées par le fournisseur. Les plus gros ToolDef incluent
edit_plan4574,search_code4346,callees3301octets Debug. «Non utilisé dans ce rouge»
ne veut pas dire «inutile au parcours qui construirait réellement le catalogue».

Les Turn JSON complets et ToolDef sont restaurés ; response_format=None pour
l'orchestrateur est recoupé avec Agent::new/options clonées et les5calibrages.
Ce champ n'était pas sérialisé par ReadingTime : pas de reconstruction exacte
revendiquée pour les scouts à format potentiellement structuré.

## Appels observés et raccourcissements mesurés

10appels,5noms : list_files4,read_file3,list_declarations1,read_declaration1,
run_command1. Les listings root/pieces/src à profondeur1 rendent surtout les
dossiers ; depth=all trouve enfin les pièces. Le view du worktree est écarté
4fois avec l'avertissement qui indique de lire cette tâche sans view. Pas de
perte d'autorité projet démontrée ; c'est un détour et un besoin de clarté.
README ne contient que «Petit dépôt»,src/lib.rs que bonjour ; aucune instruction
métier trouvée là. La lecture modeles.json132lignes est utile et conservée.
La lecture backend.json est annoncée pour «voir l'outillage disponible» ; elle
ajoute11835octets Debug de résultat. La commande Python échoue sur openpyxl.

Mesures contrefactuelles sur la dernière entrée : appels/réponses appariés
retirés du seul historique, **les41ToolDef conservés intégralement**, sortie et
tarifs inchangés. Charges et réserve scout historiques conservées dans le calcul :

| Historique raccourci | Unités économisées | Projection USD |
| --- | ---: | ---: |
| 3listings initiaux, garde depth=all | 3123 | 0.10060020 |
| Lectures README + lib.rs | 1237 | 0.10116600 |
| Ensemble de ces deux cas | 4358 | 0.10022970 |
| Inspection complète backend.json | 12006 | **0.09793530** |

Les seuls petits détours ne suffisent donc pas à franchir cette admission.
L'inspection complète évitée aurait suffi arithmétiquement ; cela ne prouve PAS
que le modèle aurait su construire sans cette lecture. Lire avant d'éditer une
déclaration reste nécessaire ; ici le but annoncé était l'inspection d'outillage,
dont les41descriptions sont déjà reçues. Une lecture plus ciblée est une piste,
pas une consigne métier à injecter. Ces variantes ne sont pas des prompts à
envoyer : narration gardée et décisions alternatives non qualifiées. Le calcul
ne prédit ni le cache ni les décisions/coûts d'un parcours réellement différent.

## Disponibilité n'est pas découvrabilité

Le catalogue INITIAL réel ne contient directement ni describe_document,
document_range,read_workbook,sheet_value, ni run_graph/AgentTurnNode. graph est
un INSPECTEUR de graphe, pas le lanceur. Il contient create_backend,declare,
declare_set et les lecteurs de déclarations ; une extension déclarative est
possible en principe et le contrôle TS public a qualifié un exemple neutre,
mais pas sa découverte spontanée dans cet essai.

create_backend explique les gabarits «notebook,memory,code…» et un dossier de
gabarit ; template n'a pas d'enum et l'aide ne cite pas données. list_declarations
ne liste que les9déclarations du backend code courant, dont les noms des deux
exemples previous_step. Le modèle ne lit pas leurs contenus. Le manifeste code
est lu ; aucun create_backend n'est tenté. Il serait donc faux d'écrire «il a
ignoré des lecteurs documentaires déjà offerts à sa racine». La disponibilité
native sur le parcours données de TTY ne qualifie pas cette découverte initiale.

Le système effectivement rendu distingue le projet de la machinerie IDE et
demande de ne changer les déclarations que si le backend lui-même est demandé.
C'est un indice d'orientation déjà visible, pas une cause expérimentale du choix
Python. Aucune nouvelle aide ou recette concession n'est ajoutée ici.

Piste gratuite utile : rendre vérifiable, depuis le catalogue initial et la même
déclaration de capacités, comment découvrir les gabarits/lecteurs génériques
sans source interne, puis lire leurs contrats. Ne pas supprimer les outils de
construction/délégation parce que ce rouge ne les utilise pas, ni imposer un
backend ou une méthode au modèle. Réutiliser les contrôles TTY/publics existants,
aucun second exécuteur ou troisième paiement. Autre piste distincte : qualifier
localement l'orchestration d'une phase auxiliaire dont l'attente expire sans
annuler son appel ; aucune réserve ne doit être libérée tant que son coût reste
inconnu. Ni hausse de délai/cap ni désactivation silencieuse du scout.

## Coordination UI et conservation

Archi confirme : frontière projection TaskThread de son côté si une reprise
lui est attribuée ; aucun verrou/édition UI actif. Futur témoin suggéré sur
EXACT4077+ticket993 : Ledger privé, refused/ended réels sans Callback/fournisseur,
mailbox puis API conversation/verbose puis DOM motif/état arrêté et isolation
seconde tâche. Recouper ED avant diff ; préserver useAnchor/ACK. Aucun ancien
vert bootstrap transféré, aucun fichier UI/Nav/film modifié par ce lot.

PC : ~/.cache/rag3weaver-build/banc-concession-second-offline-review-20261204/.
native-input-bound-review.json,reservation-timeline-review.json,
context-and-discovery-review.json,role-cost-and-correction.json et validations.
Manifeste21pièces SHA256
**ff9befccc265ea5aa15b358762c8fdbbb5d300de8208f8165deac2d52cb8a9a6**.
Les deux manifestes des essais réels restent identiques. Aucun secret, nouveau
fournisseur, changement de tarifs/caps/borne, ou troisième tentative.
