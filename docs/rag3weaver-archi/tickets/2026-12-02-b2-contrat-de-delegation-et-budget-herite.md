# B2 : contrat indépendant de délégation et budget hérité

- **État** : en cours, contrat et témoins synthétiques avant raccordement réel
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
