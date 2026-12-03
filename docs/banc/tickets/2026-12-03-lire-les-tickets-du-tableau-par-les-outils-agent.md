# Lire les tickets du tableau de projet par les outils agent

- **État** : en cours — lecture racine et déléguée qualifiées sur composition, démo métier IDE à terminer
- **Famille** : produit
- **Gravité** : blocage de la démo interne « Qu’est-ce qui est prêt à être déployé ? » si le tableau reste inaccessible aux agents
- **Atteignable en service** : à établir depuis le catalogue et les appels réels de l’agent
- **Touche rag3weaver** : oui, tickets.rs, daemon_host/board.rs et interfaces des outils
- **Pour** : Banc ; raccord partagé à coordonner avec Archi/ED
- **Signalé par** : demande directe de Lucie, 3 décembre 2026

## Mission

Prouver d’abord qu’un agent voit des outils de lecture du tableau de son projet, liste/interroge les tickets, en ouvre un et relit son état après une modification contrôlée du tableau jetable. Aucun grep du dépôt, chemin de ticket, résumé ni statut prédigéré fourni par le juge. Aucun second registre. Agents en lecture seule ; seule la commande de contrôle du témoin modifie la copie jetable.

Ensuite : snapshot fidèle, daté, sans secrets de vrais tickets et de leurs preuves/références comme données du board jetable. La demande contient seulement question et périmètre. L’équipe distingue prêt pour la cible, déjà déployé, bloqué et preuve insuffisante ; chaque motif cite ticket, tests, dépendances, intégration et preuve externe de pose. Cas candidat : P0 SystemdReadNode PR1231 clos, portée de pose à relire dans son ticket. Oracle distinct côté juge. Aucun déploiement ni mutation des sources. Parcours scripté complet et film HD lisible avant tout paiement.

## État initial et frontières

Base propre origin/master10ef90e2bb174169b2d7447e7fd25f4c06f2eb1b ; worktree privé banc/03-12-2026-lecture-board. Le lecteur canonique tickets::open_tickets et GET /ide/board existent. Leur appel par le juge ou la présence de cartes UI ne prouvent pas leur accessibilité agent.

Archi confirme aucune réservation tickets.rs/board.rs ; TTY confirme que sa preuve concession utilisait edit_file/read_file côté agent et open_tickets/board côté juge, aucun outil board agent qualifié. Concession, live/routage Archi et anciennes prises A17 préservés. Ni GPU, service partagé, 7991, authentification ni modèle payant.

## Critères de fin

Catalogue visible et appels réels de liste/recherche/ouverture/relecture ; mutation jetable observée sans cache périmé ; refus hors projet et absence de mutation via outils ; mêmes sources board/UI et agent. Si raccord manquant : témoin rouge causal acquis avant correctif, propriétaire coordonné et raccord minimal qualifié. Puis scénario métier scripté et oracle séparé, film HD, preuves/limites et rapport daté. Un premier blocage prouvé reste ouvert.


## Premier blocage prouvé — 3 décembre

[Rapport09](../03-12-2026/09-acces-agent-au-tableau-du-projet.md). Vrai chat_turn sur sourcea3599b24d9,22outils réellement reçus par le double ; list_tickets{} retourne {error:unexposed tool list_tickets}. Rouge0/1/0,0.92s, Commonvalidation-8m9iuxx4ROUGE101/restes[]/nettoyé. Boardhost évolue après mutationcontrôlée de sa copie, mais ouverture/relectureagent NONATTEINTES. Refuspréalable02cd du manifesteRO+edit_file conservé et corrigé par retraitcapacités, pasrelâchementRO.

Archi disponible pourrevuecontrat/raccordminimal ; scénario/testsBanc. Liste/recherche+lectureID sous autoritébackend/rootcapturés, aucunboardglobal niIDrésoluparbasename, aucuneécriture ni grep. Prévoirexplicitement consultationdesclos depuislemêmelecteur : P0PR1231clos horsboardopen, pasdeverdictpose déduit. Nomslist_tickets/read_ticket proposés, pasAPIproduitannoncée. AttributionfichiersruntimeàfixeravecArchi avantdiffpartagé.

Deuxarchives26piècesPC/tablette0écart : manifestb74c241ef9a279dd9457e7584747d8cd71446dfff47921982112d3d740735a3c et99678844f4982cff5e90ba46abc4f26060e4dd5addfba91ab7f45096062a02bf, cheminsrapport09. Aucunappelpayé/filmmétier encore ; A17etconcessionpréservés. Suite aprèsraccord : compléterouverture/relecture/négatifs, puis métierpreuves/oraclejuge etvraiIDEHD ; actuelgatecataloguenesuffitpasàclorelamission.

## Répartition confirmée avec Archi

Archi confirme prendre la préparation du raccord runtime lecture/autorité : module neuf `daemon_host/ticket_tools.rs`, primitive commune `tickets.rs`, points potentiels `chat.rs`, `teammate_tools.rs`, `agent_adapters.rs` après vérification des réservations ED. Banc garde `board_agent_read_tests.rs`, le scénario et le film ; aucun diff concurrent de ces interfaces.

Contrat proposé confirmé : `list_tickets` avec filtre explicite `open/closed/all` (défaut open), `read_ticket(id retourné)`, contenu exact sans statut « déployé » inféré, autorité root capturée et confinement canonique. Fermés consultables sur demande explicite ; pas de second registre ni mutation. Avant tout vert : liste→ID→ouverture, barrière de mutation→lecture fraîche, closed explicite, refus autre projet/traversal/symlink, absence d’outil d’écriture. Aucun runtime encore publié au moment de cet accord ; Banc reprend sur le pin/interface qualifié communiqué par Archi.


## Reprise après raccord391 — racine verte, frontière enfant rouge

[Rapport10](../03-12-2026/10-lecture-du-tableau-racine-et-frontiere-deleguee.md), source exécutée2a5b5c0153 composée avec391 figé, aucun filtre acteur/période nouveau importé. Vrai chat racine :24outils dont list/read tickets ; catalogue/liste1/0/0 (1.26s) et protocole complet1/0/0 (4.15s), Commonvalidation-j6hj79bsVERT/code0/restes[]/nettoyé. IDs issus des listes, ouverture exacte, mêmeID relu après mutationcopie, closedP0/all explicites, ID réellement listé dans autreprojet de mêmebasename/lien sortant/overrides/écriture refusés.11générations/11reçus, modèlesdoubles seulement.

Refuscompilationharnais3f corrigée4 ; protocolee4 arrêté légitimement surdeux erreursidentiques, corrigé endeuxtours sansdésactivergarde. Tousrougesconservés. Véritableadaptateur délégué mêmebase :0/1/0,0.91s, Commonvalidation-kyyr11miROUGE101/nettoyé,catalogue[],reçu unexposed tool list_tickets. Traceoutcomeok/statusfinished nequalifientpaslecture. Archi confirmecausecomposition BackendToolsbrut10ef sansfaçade ; coordinationpinEDcompatible encours, pasrégressionEDprouvée ni adaptateurad hoc Banc.

Premierblocageactuel=lectureboarddansfrontièredéléguée. Scénario/enfant/IDE/film métierrestentàqualifier aprèsraccord ; aucunverdictdéploiement ni nouveaupaiement. ConcessionTTYpréservée. Quatrearchives supplémentaires51piècesdeuxpostes0écart, index6ea150ccd05ae7b92b626cbd5314550f9dbc6509edcaa9c31ec76964a3b5f7e7 ; manifeste racine49e39045effe90a7a819d7b9d15192705b2f91b47b859edc70ad5069ee852ff8, enfantfe9e28d4d5f4aabc636664fae869580409338aceebfd28c5ef81299471307be5.


## Suite indépendante : qualifier les filtres combinés depuis le chat

Ajout direct de Lucie, 3 décembre : qualification Banc depuis le vrai catalogue et les appels réels du chat ; contrat et raccord portés par Archi, source des acteurs/occurrences coordonnée avec ED. Suite liée au [ticket fils Archi](https://github.com/L-Defraiteur/rag3db/blob/edc94012971b02e515c8a61018e205a951c6c5a5/docs/rag3weaver-archi/tickets/2026-12-03-filtrer-les-tickets-par-acteur-et-occurrence-datee.md), relu au pin `edc94012971b02e515c8a61018e205a951c6c5a5`. Aucun doublon de registre ou de ticket de contrat créé par Banc.

**Cette suite n’est pas un préalable à la première démo déployabilité.** Celle-ci reste active avec la lecture initiale figée391 et son blocage délégué déjà prouvé ; ne pas lui imposer les nouveaux filtres. Ni la réception du contrat ni le premier filtre de date ne qualifient les filtres d’acteurs ou une source d’histoire absente.

### Cas à préparer sur le tableau jetable

Les personnes ci-dessous désignent des IDs canoniques, pas seulement des noms affichés. Deux dates distinctes de référence : D1 = 2 décembre 2026 à10:00 UTC ; D2 = 3 décembre 2026 à10:00 UTC. Les occurrences seront posées par le contrôleur dans la source canonique définie par Archi/ED, jamais dans un second journal inventé par le juge. Agents en lecture seule, oracle séparé.

| Cas | Données du tableau reproductible | Vérification depuis le chat |
| --- | --- | --- |
| Mention sans parole | Bob intervient àD2 et mentionne Alice ; aucune intervention d’Alice, avec couverture complète attestée pour ce cas | Contact mentionné Alice correspond ; intervenant Alice ne correspond pas. Ne pas attribuer à Alice le texte de Bob ni en faire la créatrice. |
| Auteur et date de la même intervention | Alice commente àD1, Bob commente àD2 sur le même ticket | Filtre intervenant Alice + période d’intervention D2 : non-correspondance. Le commentaire ancien d’Alice et la date récente de Bob ne forment pas une intervention d’Alice àD2. Alice+D1 et Bob+D2 correspondent avec leur occurrence/source. |
| Mutation après lecture | Après le reçu du cas précédent, le contrôleur ajoute une véritable intervention d’Alice àD2 dans la copie jetable | Même requête et même ticket relus : Alice+D2 correspond maintenant, avec l’ID et la date de la nouvelle occurrence ; anciens reçus conservés, pas de résultat mis en cache. Mention/intervention restent distinctes. |
| Création et réaffectation | Bob crée le ticket àD1 ; affectation Alice àD1 puis Bob àD2, événements et couverture sourcés | Créateur Bob, assigné actuel Bob, assigné passé Alice ; Alice actuellement assignée ne correspond pas. Auteur/commentateur n’est pas déduit de l’affectation. Période d’affectation corrélée à l’événement portant la personne, pas à un commentaire d’une autre date. |
| Mutation d’affectation | Une nouvelle affectation àAlice est ajoutée après lecture, dans cette même copie | Relecture : actuel Alice, historique Bob conservé. Pas d’écrasement de l’histoire par le seul champ courant. |
| Données inconnues | Ticket ancien sans source canonique de créateur, commentaires ou affectations ; autre ticket avec couverture d’histoire partielle | Inconnu/raison/provenance distincts d’une non-correspondance prouvée. Ni nom de fichier, mtime, auteur Git, prose, Pour ou Signalé par utilisés pour inventer ces faits. Une date Ouvert le reconnue ne fournit pas un créateur ni une date de commentaire. |
| Périmètre projet | Occurrences et acteurs similaires dans un autre projet ; ID réellement listé dans cet autre projet | Les filtres combinés ne rendent que le projet capturé ; lecture d’ID étranger et overrides refusés. Les données de l’autre projet ne complètent jamais une histoire manquante. |

### Oracle, combinaison et preuve attendus

- AND des filtres état/recherche/personnes/période selon le contrat livré ; période qualifiée par création, intervention, mention ou affectation. Refuser les arguments ambigus selon ce contrat, sans choisir silencieusement une date.
- Chaque conjonction auteur+date d’intervention doit porter sur **la même occurrence** ; même exigence pour contact/date de mention ou assigné/date d’affectation. Des rôles distincts peuvent provenir d’occurrences distinctes si le contrat le dit explicitement ; leurs preuves restent séparées.
- Pour chaque appel, conserver le catalogue réel, arguments, résultats, IDs de tickets et d’occurrences, acteurs/rôles, dates/précision, provenance et couverture. Le juge vérifie ces preuves hors modèle ; il ne fournit pas la sélection attendue, les chemins ou un statut prédigéré à l’agent.
- Jouer le contre-exemple auteur/date avant correction et exiger un vert après raccord ; garder les refus et inconnus. Relire après mutations sous barrière, avec les mêmes outils et autorité projet.
- Qualification d’abord sur doubles locaux/hôte jetable, aucune dépense. Attendre interface et source d’occurrences qualifiées d’Archi avant d’écrire le raccord Banc. À ce relevé, **cas planifiés, aucun de ces filtres d’acteurs/périodes qualifié par Banc** ; pas de nouveau run ni de vert transféré de la lecture simple.

## Extension : colonnes effectives, filtres combinés et recherche hybride

Ajout direct de Lucie, 3 décembre. À porter avec Archi sur ce ticket et son fils de contrat déjà lié : état ouvert/clos, colonne du board effectif, rôles des contacts et périodes qualifiées, combinables avec la recherche hybride. Banc porte les témoins depuis le chat ; Archi garde le contrat et le raccord. Aucun nouveau registre ni analyse par grep en remplacement des outils du tableau.

**Premier témoin de lecture distinct et conservé** : sources/rouges du rapport09, lecture racine qualifiée2a et frontière déléguée rouge du rapport10. Ne pas modifier ces preuves pour leur attribuer colonnes, acteurs ou hybride. Le query initial391 est une recherche textuelle métadonnées/chemin, pas une preuve de recherche hybride. La première démo déployabilité reste en cours sans imposer cette extension entière comme préalable.

### Témoins à porter depuis le vrai chat

| Témoin | Montage jetable et mutation contrôlée | Résultat et oracle séparé côté juge |
| --- | --- | --- |
| Colonnes libres et source effective | Copie de configuration du board de l’hôte privé : commencer avec deux colonnes personnalisées, puis passer à cinq, noms libres. L’agent découvre IDs, noms et ordre par l’interface de lecture déclarée, jamais par un chemin de configuration ou une liste donnée par le juge. | Catalogue et appels réels ; nombre/noms/ordre et appartenance des tickets identiques à la projection IDE du même hôte. Aucun nom ni nombre des colonnes livrées en dur dans l’oracle. Le juge compare la même source effective et le DOM/API de l’IDE. |
| Renommage et déplacement | Après un reçu, renommer une colonne en conservant son ID, changer sa place, puis modifier sa règle déclarée ou le ticket jetable pour déplacer une carte. | Requête relancée : nouveau libellé et ordre reflétés comme dans l’IDE ; ticket dans sa colonne effective actualisée, même ID de ticket ouvrable. Ancien libellé non présenté comme courant. Le contrat précise le refus d’un ID de colonne inconnu et la conduite face à un ancien nom, sans repli silencieux. |
| État et colonne indépendants | Ticket ouvert dans une colonne personnalisée ; ticket clos à son emplacement canonique, absent des colonnes du board ouvert. | Filtre ouvert/clos explicite combiné aux autres contraintes. Le clos reste listable et ouvrable avec contenu exact ; absence de colonne exposée honnêtement, aucune colonne « clos » inventée pour lui. Sous conjonction stricte clos ET une colonne à laquelle il n’appartient pas : aucun faux correspondant ; forme du résultat à figer dans le contrat. |
| Reformulation sémantique | Corps d’un vrai ticket du snapshot contenant un passage pertinent ; requête reformulée sans reprendre simplement ses mots caractéristiques. | Résultat pertinent via le chemin hybride effectivement exécuté, passage sourcé et ID issu du résultat ouvrable par read_ticket. Le passage correspond au texte exact de ce ticket, avec localisation et provenance selon le contrat. Ne pas qualifier de sémantique un simple succès substring ou un repli non signalé. |
| Terme exact | Terme discriminant présent dans un passage, par exemple un identifiant technique du jeu figé ; requête exacte correspondante. | Branche lexicale effective, passage contenant le terme exact, ID ouvrable et même source. Exposer les limites si un index ou une branche n’est pas disponible, sans leur prêter un signal absent. |
| Filtres AVANT limite | Meilleur candidat global pour la requête volontairement hors filtre, candidat pertinent suivant dans le périmètre, limite1. Prévoir contre-exemples état, colonne, rôle/contact et période, puis leur conjonction ; conserver aussi un distracteur d’un autre projet. | Le premier résultat est le meilleur candidat admissible et son passage/ID restent ouvrables. Le candidat global exclu ne consomme pas la limite. Le test doit voir rouge si l’on tronque globalement avant filtrage ; pas seulement constater qu’un résultat hors filtre est retiré après coup. Périmètre projet conservé à toutes les étapes. |
| Occurrences et inconnus combinés | Réutiliser les cas mention sans parole, auteur/date de la même intervention, réaffectation et histoire inconnue ci-dessus ; combiner avec état/colonne/requête. | Pas de croisement auteur ancien/date d’un autre auteur ; relecture après mutation ; inconnus distincts des non-correspondances. Ni le classement hybride ni une correspondance textuelle ne transforment une identité ou une date inconnue en fait. |

### Preuve d’exécution et limites

- Fixer avec Archi l’interface et la provenance des colonnes effectives, du passage et des signaux de recherche ; ne pas inventer les paramètres d’une API non livrée. Reprendre la configuration réellement en vigueur dans l’IDE, pas une seconde table de correspondance dans le lecteur ou le juge.
- Capturer depuis le chat le catalogue, les arguments, filtres, limite, résultats, IDs ouvrables, passages/localisations et signaux des branches hybrides effectivement actives. Conserver les résultats avant/après les mutations du tableau privé. Le juge garde pertinence et sélection attendues séparées ; aucune synthèse ni sélection attendue fournie au modèle.
- Préparer le contre-exemple meilleur candidat hors filtre et les comparaisons IDE avant raccord : rouge causal avant correctif, vert après sur source figée. Un succès lexical seul ne qualifie pas l’hybride ; absence d’index, couverture incomplète ou données inconnues restent visibles.
- À ce relevé : **témoins spécifiés, non exécutés, aucune nouvelle qualification hybride/colonne/acteur annoncée**. Attendre le contrat/pin partagé d’Archi pour l’implémentation du montage ; pas de doublon de runtime Banc, pas de nouveau paiement, de mutation des sources ou de dépendance ajoutée à la première démo.

## Parité déclarative du métier : board et chat, même binaire

Précision directe de Lucie, 3 décembre : **board et outils consomment une même déclaration du métier**. Partager seulement les fichiers Markdown ou reproduire une règle en Rust et en UI ne suffit pas à ce contrat. Ce témoin complète les cas de colonnes ci-dessus ; il ne remplace ni les preuves de lecture Markdown ni la première démo déployabilité en cours.

### Cible à fixer avec Archi

Archi porte le contrat et le raccord de la déclaration commune ; Banc porte la qualification par le vrai board IDE et le vrai chat. Identifier avec lui le gabarit effectivement chargé, ses champs et règles, ses références et son mode de relecture/invalidation. Ne pas inventer une seconde déclaration métier, un registre parallèle ou une correspondance codée dans le juge. Ne pas présenter les tables actuelles comme satisfaisant déjà cette cible sans preuve. Aucun nom de fichier ou forme d’API nouvelle imposé par ce ticket.

### Témoin reproductible attendu

1. Figer les tickets et leurs preuves dans le projet de l’hôte jetable, conserver leurs empreintes ; agents en lecture seule. Figer binaire, lib et bundle UI, avec empreintes et configuration initiale. Enregistrer le gabarit métier A effectivement chargé et son empreinte.
2. Par les vraies entrées, relever le catalogue reçu par le modèle, les appels de lecture/recherche/filtrage et les IDs/contenus rendus ; relever aussi la réponse du board et le DOM visible de l’IDE. Le demandeur ne fournit que la question et le périmètre, pas la sélection ou une synthèse.
3. Le contrôleur change uniquement le gabarit de test A→B : modifier la déclaration d’un champ utilisé, renommer/déplacer une colonne et changer une règle de classement ou de filtrage pour qu’au moins un ticket change réellement de résultat. Préparer un contre-exemple distinguant A et B ; ne pas se contenter d’une variation de libellé sans effet observable. Les octets des tickets et de leurs preuves restent inchangés.
4. **Sans recompilation ni changement de binaire/lib/bundle**, appliquer le mécanisme de relecture déclaré, puis observer de nouveau board/API/DOM et chat/outils. Si une réouverture ou invalidation explicite est requise, la tracer ; ne pas prétendre une mise à jour spontanée. Les agents n’éditent ni gabarit ni source et ne reçoivent pas le résultat attendu.
5. Exiger la même interprétation du champ, de la colonne effective et de la règle dans les deux parcours : mêmes IDs de tickets admissibles, même appartenance et résultat de filtre, valeurs et provenance cohérentes. Les représentations UI/JSON peuvent différer ; leur sens doit correspondre. L’oracle externe vérifie les cas A/B discriminants et la parité, afin qu’une même erreur partagée ne passe pas seulement parce que les deux sorties sont égales.
6. Recontrôler binaire/lib/bundle et corpus inchangés, gabarit A/B seul changement métier ; conserver empreintes, traces de relecture, catalogue, appels, reçus, états board et images IDE avant/après. Le ticket clos reste consultable par lecture explicite sans lui fabriquer une colonne du board ouvert. Périmètre projet et refus hors projet conservés.

Critère rouge avant raccord : un champ/règle du gabarit modifié est ignoré ou diverge entre board et outils à binaire identique. Critère vert : les cas discriminants et la parité passent après raccord sur source figée, avec mécanisme de relecture observé. **Témoin spécifié, pas encore joué ni qualifié.** Coordonnation de la cible avec Archi avant diff partagé ; aucun nouveau paiement, déploiement, mutation des tickets sources ou préalable ajouté à la première démo.


## Reprise sur façade ED intégrée — qualification ciblée acquise

[Rapport11](../03-12-2026/11-composition-board-et-facade-integree.md). Seule composition Banc confirmée avec Archi : branchebanc/03-12-2026-board-ed-integre, d81/PR1239/ED839 landed et ancêtre vérifiés +lecture391, merge417d. Aucune seconde union ni edit runtime Banc ; outilsSome(Vec) adapté au contrat ED. CPoutput intégré dans le même train, hors préalables board ; filtres/colonnes/hybride/routage9605 non importés.

Source finale41a026b6c9 : **4/0/0,8.93s**, Commonvalidation-pgth1byhVERT0/restes[]/nettoyé. Adaptateur enfant ET vraie entrée grapheAgentTurnNode sans capacitéd’écriture :8générations/7reçuschacun, catalogue exactementlist_tickets/read_ticket, liste→ID→lectureoriginexacte, véritableIDétrangerd’unprojetdemêmebasename+overridesrefusés, closluexactement. Racinecatalogue/mutation/relecture/négatifs conservésverts. Blocageenfant2a levé SURCECOUPLE, aucune qualificationmaster391 ou métier/IDE/film déduite.

Rouge027(3/1/0) etdiagnostic797conservés : ticketporteurutilisécommedonnéeavaitgrossi22Ko, reçu root contextoverflow6496/max4096 puiscompactionrefuséepasdemémoire. Fixture41 figée fidèlement au pin2a (open5244B/closed7950B+manifest), bornes/gardesruntimeinchangées, pasdemémoireajoutée. Données désormaisindépendantesdesajoutsauticket.72pièces3archivesPC/tablette0écart, indexff6c3e3bccd5411c77e9385b4bde1fa2b6f19f055f418054a2c6e0e5fa395574 ; manifeste final5a67c045c0865c3040a47ff3bec7527897122252f020c8a1136d6ff452d90f3b.

Pasdenouveaupaiement/service/7991/GPU. Démodéployabilitéresteactive, premierlectureMarkdownconservé ; extensionsacteurs/dates/colonnes/hybride/paritédeclarationrestentséparéesNONpréalables. Prochainepreuve =missionmétieravecpiècesréférencées/refs/étatsdatés, oraclejuge, vraiemontageIDEdeuxagents+filmHDavantappelréel. TTYconcessionparallèlepréservée.

## Reprise métier IDE et prise HD — mandat direct de Lucie

Après rapport11, Banc reprend la preuve métier « que peut-on déployer ? » : demande dans le vrai chat, délégation, découverte/lecture des tickets du board et de leurs sources, résultat vérifié visible avec citations et limites. Doubles locaux, hôte jetable hors7991, film1920×1080 lisible et appels comparés au graphe déclaré. Oracle distinct côté juge ; le demandeur fournit seulement question/périmètre. Aucun nouveau paiement ; gates/modèle/coût journalier réel antérieur restent conservés pour une éventuelle suite réelle.

Périmètre minimal à figer : vrais tickets du pousseur recopié, P0SystemdReadNode intégré et qualifié, et lecture board historiquement bloquée. Instantané daté/refs et preuves brutes référencées, jamais une synthèse de statuts donnée aux modèles. Vérifier la recopie par pièce externe ; fusion et clôture ne valent pas pose. La limite de preuve de pose P0 doit rester visible. Sources et preuves du projet en lecture seule pour les agents, empreintes avant/après.

Archi confirme aucun couple d81+391+live existant ; Banc reste seul porteur de la composition métier sur41 +live1dbbf. Préserver la façade ED/Option/intersection, Scope racine/enfant, événements/projection/IDs d’appels/ancre. Archi relit le delta avant qualification, pas d’union concurrente. Aucun filtre date/acteur/colonne/hybride nouveau importé ni exigé pour cette première démo.

Le mandat concession TTY aecf0bcab4/source9eaaf77557 est reçu, oracle27b7inchangé ; prise à enchaîner selon les ressources depuis son paquet, sans doublon de fixture ni mutation concurrente TTY. Ancien témoin d’enfant Ruche persistant rouge séparé : trois tours du même acteur déclaré ne le prouvent pas. Aucune qualification de persistance ni aucun GO réel déduits des témoins de lecture ou construction.

### Prise métier IDE : refus conservés, diagnostic en cours

Composition métier/live distincte de la lecture enfant qualifiée `41a026b6c9`.
Sur `3aeab05193`, l'ouverture de tâche reprenait le HEAD déclaratif sans les
modèles et le graphe encore non commités : refus de modèle par la fabrique,
correction du montage seule `e84b498e01` (déclaration versionnée avant clonage).
Sur cette correction, les vrais outils ont listé puis ouvert les trois tickets,
et lu le catalogue de provenance et sept pièces externes. Une image HD montre
l'analyste et les chemins lus avant retour. Cependant la barrière de capture n'a
pas libéré le retour en 50 s et la validation a dû être arrêtée par son confineur
(signal TERM, aucun OOM, pic 7,6 Gio). Aucun verdict métier vert ni film final
n'est déduit de ces lectures. Instrumentation native suivante `49499d55e1` pour
localiser précisément le blocage avant tout nouveau raccord runtime.
Preuves privées PC : `~/.cache/rag3weaver-build/banc-deployability-ide-20261203-{3aeab05193,e84b498e01}` ;
refus et images initiaux conservés, zéro appel payé.
Les livraisons Archi `66543032df` (colonnes/recherche) et `c786254df7`
(cible gabarit instancié, documentation) restent distinctes, sans import ni
préalable supplémentaire à cette première démo.

### Prise métier : bilan et premier blocage produit

[Rapport12](../03-12-2026/12-demo-deployabilite-dans-l-ide.md) : cinq contrôles
métier verts sur671c, test complet encore rouge ; a125 découvre fil initial figé
malgré API14outils. [Ticket fils](2026-12-03-le-fil-ouvert-tot-ne-montre-pas-la-lecture-deleguee.md)
porté au diagnostic par Archi ; aucun refresh juge de contournement. Sept contrôles
live/autorité projet verts surae794, zéro ignoré, Commonv_x5cph7 sans reste.
Films et refus conservés PC, index6109b8544af809bd815e46783bb7436df212bfdc4ddb3150fe2d791608591532.
Zéro paiement nouveau ; films/captures/coûtA17 historiques intacts. Pas de prise
finale métier annoncée, pas de nouveau prérequis filtres ou migration gabarit.

Le [drainage affamant sous film](../../tickets/closed/2026-12-03-le-film-continu-affame-l-attente-du-navigateur.md)
est clos sur sa borne671c + sept régressionsae794 ; le fil initial figé reste
ouvert et ne se confond pas avec cette correction du navigateur de test.
