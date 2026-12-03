# Lecture du tableau : racine qualifiée, frontière déléguée encore rouge

## Résultat

Sur la composition Banc **`2a5b5c0153`**, le vrai chat racine voit les outils, liste les tickets de son projet, ouvre un ID issu de la liste et relit le contenu exact après modification contrôlée du tableau jetable. Consultation explicite du ticket clos P0/PR1231 et contrôles négatifs exercés. **Deux témoins verts, aucun ignoré**.

La frontière suivante est prouvée séparément : le vrai adaptateur délégué de cette base reçoit un catalogue vide et `list_tickets` retourne `unexposed tool list_tickets`. **Un témoin rouge, aucun ignoré**. Le blocage reste sur la composition avec la façade partagée d’ED ; ce n’est pas une régression attribuée à sa source qualifiée. Pas de démo métier complète, de film nouveau ou de paiement sur cette base.

[Ticket porteur](../tickets/2026-12-03-lire-les-tickets-du-tableau-par-les-outils-agent.md). [Rapport09](09-acces-agent-au-tableau-du-projet.md) : rouge initial catalogue racine absent, conservé sans réécriture.

## Composition et frontière de responsabilité

Merge Banc `9615624881` : branche Banc et raccord Archi figé `391aa573efacf094cc6c687de81c4cf67cad2797`, base master `10ef` seule. Archi livre 12 CPU verts et F9 exact 9/9, rapport de preuves source `337cf00186`, `docs/rag3weaver-archi/03-12-2026/08-lecture-des-tickets-par-agent.md`. La qualification Banc ci-dessous est distincte. Aucun filtre acteur/période de son nouveau lot `c60493dda6` n’est importé.

Produit : `ticket_tools.rs`, lecteur canonique commun `tickets.rs`, composition `OutilsDuChat`. Banc ne modifie aucun runtime ; il porte les modules `board_agent_read_tests.rs` et `board_agent_protocol_tests.rs`. UI board, concession TTY, anciens films/coûts A17 et sources réelles préservés.

## Protocole réel du chat racine

Doubles LLM locaux seulement, vrai hôte/chat_turn/façade/outils. Catalogue réellement fourni à chaque génération, reçus d’outils et états conservés. Le modèle reçoit la question et le périmètre, pas une liste ou des chemins de tickets ni un classement préparé.

La base du tableau jetable contient deux Markdown réels fidèles au pin exécuté : ticket porteur ouvert et ticket P0 SystemdReadNode clos. Cette petite base sert au protocole d’accès ; elle ne prétend pas constituer le futur dossier métier avec l’intégralité de ses preuves externes. Le juge ne déduit aucune pose de l’état clos.

Le modèle scripté effectue :

1. `list_tickets {}` ; découvre l’ID dans le résultat, sans le fabriquer depuis un chemin.
2. `read_ticket` de cet ID ; contenu comparé octet pour octet à la source.
3. Barrière après réception réelle ; le contrôleur modifie uniquement le champ État de la copie jetable. Même ID relu ensuite ; les nouveaux octets exacts sont exigés.
4. `list_tickets {state:"closed", query:"SystemdReadNode"}` puis lecture exacte de l’ID clos retourné ; `state:"all"` retrouve les deux tickets. Query porte sur métadonnées/chemin, pas sur tout le corps.
5. Cas adversariaux de contrôle : ID réellement listé dans un autre backend de projet, lien sortant remplaçant le ticket déjà découvert, overrides project/path et tentative `write_ticket`. Tous refusés. Aucun contenu extérieur lu ou écrit.

L’ID étranger est obtenu par un véritable appel de la même façade sous l’autre backend ; les deux répertoires de projet portent volontairement le même basename. Ce jeu adversarial est réservé aux contrôles de refus, pas à une sélection de tickets métier donnée dans la demande. Les IDs et lectures normales proviennent des résultats de l’agent.

La source du tableau est le lecteur canonique partagé, aucun second registre. Le témoin court observe aussi le changement dans `host.board()`. Dans le protocole long, le contrôleur lit la source canonique pendant le tour retenu pour ne pas attendre un verrou de backend que ce tour tient ; la lecture fraîche par l’agent est prouvée par son véritable reçu.

Le catalogue racine compte **24 outils**, dont list_tickets/read_ticket ; edit_file/run_command/write_ticket absents. Déclarations read_only/task_writes=false/commands off conservées. Les seuls changements du ticket jetable et du lien sont faits par le contrôleur. Sentinel extérieure et ticket clos inchangés.

## Résultats et rouges intermédiaires

| Source et contrôle | Résultat | Portée |
| --- | --- | --- |
| `3f5e5d46e9` | refus compilation E0597 du harnais : façade temporaire conservée au-delà de son inner ; corrigé `e4f45db1d5` | rouge conservé |
| `e4f45db1d5` | catalogue/liste 1 vert ; protocole 1 rouge à la garde d’erreur répétée | rouge conservé |
| `2a5b5c0153`, catalogue/liste | 1 PASS / 0 FAIL / 0 ignored, 1,26 s | validation-j6hj79bs |
| `2a5b5c0153`, protocole racine | 1 PASS / 0 FAIL / 0 ignored, 4,15 s | même portée VERT/code0/restes[]/nettoyé |
| `2a5b5c0153`, adaptateur délégué | 0 PASS / 1 FAIL / 0 ignored, 0,91 s | validation-kyyr11mi ROUGE/code101/restes[]/nettoyé |

Le protocole e4 mettait successivement les refus d’ID étranger et de lien sortant dans un seul tour : mêmes outil/erreur, donc arrêt légitime de la garde. La correction sépare ces cas en deux tours d’agent ; aucune garde ni exigence de refus désactivée. Le second message dit seulement de poursuivre la vérification en lecture seule. La pause de mutation reste dans le premier tour.

Protocole final : **11 générations locales, 11 reçus d’outils**. Le résultat ne mesure pas un budget ou une performance de modèle réel et ne prouve aucun choix autonome d’un prestataire.

## Rouge de l’équipier délégué

Un backend de code privé et le véritable `host.agent_adapters(...)("teammate").turn` sont utilisés avec les outils list_tickets/read_ticket autorisés dans TurnInput. Le rôle small résout un modèle explicitement synthétique, remplacé par CallbackLlm ; aucune connexion au prestataire. Prompt = même question/périmètre, pas de chemin de ticket.

Deux callbacks enfant ; catalogue `[]`, reçu réel `{"error":"unexposed tool list_tickets"}`. La trace historique de cet ancien adaptateur dit `outcome:"ok"` et son arrêt est `status.state:"finished"` : ils ne qualifient pas la lecture et ne sont pas un statut « métier terminé » prêté par le juge. Le témoin refuse précisément cette apparence et conserve le reçu.

Cause située : le rawadapter de master10ef compose BackendTools brut, sans la façade OutilsDuChat où le raccord391 expose les lectures. Archi confirme la coordination avec ED pour un pin de façade compatible et une composition distincte ; pas de deuxième adaptateur ad hoc, pas de transfert du vert racine ou concession vers l’enfant.

**Premier blocage actuel** : accès aux tickets dans cette frontière déléguée. Banc garde le rouge et attend le pin partagé ; Archi coordonne ED. Après levée : même protocole enfant/autorité et négatifs, puis snapshot métier daté complet avec preuves référencées/refs/états, oracle indépendant, vrai montage IDE à deux et film HD lisible. Ni classement prêt/déployé ni film métier ne sont revendiqués ici.

## Preuves

Sous `~/.cache/rag3weaver-build/`, quatre archives supplémentaires, **51 fichiers PC/tablette tailles/SHA vérifiés, zéro écart**. Index `banc-board-agent-proofs-20261203/index.json`, SHA256 **6ea150ccd05ae7b92b626cbd5314550f9dbc6509edcaa9c31ec76964a3b5f7e7**. Les deux archives initiales du rapport09 restent intactes et séparées.

| Dossier | Fichiers | SHA256 du proof-manifest.json |
| --- | --- | --- |
| banc-board-agent-protocol-20261203-3f5e5d46e9 | 11 | c1c83afd7b759919a084269ad194709f4f1e42c6983a9fd74353e92c15f91d06 |
| banc-board-agent-protocol-20261203-e4f45db1d5 | 13 | 093d6dc3acb486b94c5eddb38cfadbe56b979126d7539894dbe360e1e686bee8 |
| banc-board-agent-protocol-20261203-2a5b5c0153 | 14 | 49e39045effe90a7a819d7b9d15192705b2f91b47b859edc70ad5069ee852ff8 |
| banc-board-agent-child-20261203-2a5b5c0153 | 13 | fe9e28d4d5f4aabc636664fae869580409338aceebfd28c5ef81299471307be5 |

Les deux dernières contiennent `observation-summary.json`, reçus/observations détaillés dans witness/, sources exactes, pin, lib et portée Common. Répertoires temporaires exclus. Exécution poste CPU/32G/timeout, même target Banc. Aucun GPU, 7991, service partagé, identifiant ni API payante. Rien déposé au pousseur avec ce rouge connu.


## Suite datée

Le [rapport11](11-composition-board-et-facade-integree.md) reprend après intégration de la façade ED : lecture enfant directe et par graphe qualifiée sur une composition distincte d81+391, après diagnostic et correction de la fixture. Le rouge enfant2a et ses limites restent historiques, sans réécriture.
