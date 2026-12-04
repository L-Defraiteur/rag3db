# Le fil concession ne montre pas l'arrêt sur quota

- **État** : ouvert — deuxième concession4077ea7c51, observation cadrée
- **Famille** : produit
- **Gravité** : l'arrêt ne doit pas sembler une attente muette
- **Atteignable en service** : oui, un refus de budget peut terminer un tour
- **Touche rag3weaver** : oui, projection de fin dans le fil de tâche
- **Pour** : Banc, diagnostic à coordonner avec le propriétaire UI
- **Signalé par** : Banc, inspection des images du deuxième essai

Parent : [juge concession](2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md).
Preuves PC R/banc-concession-deepseek-second-20261203-utc : ended de la mailbox
contient le refus monthly_cap, final-observation terminal_attested=true ;
native-progress running=false/done=false et text sans quota. Images exportées
75s/180s : dernier outil run_command visible, sans motif d'arrêt dans ce cadrage.
On ne prétend pas avoir inspecté toutes les autres vues ni attribuer une cause.

Le modèle ne livre rien, la garde fonctionne ; ne pas masquer le rouge ni faire
porter au juge un verdict dans le produit. Ce ticket ne réserve aucun fichier
Archi/TTY et ne déclenche pas d'implémentation parallèle.

Suite gratuite si reprise : témoin local de refus terminal, reçu ended réel,
projection DOM du motif et de l'état terminé, isolation autre tâche ; rouge
avant correction. Aucun provider, nouveau seuil ou augmentation de budget.

## Reprise Archi — témoin avant correction

Source4077+ticket993, produit identique vérifié ; WT neuf PC `~/git_workspaces/archi/04-12-2026-task-terminal-quota`, branche `cx-archi-task-terminal-quota-04dec-r1`. ED confirme aucun verrou actif sur TaskThread/projection/gabarit/daemon_host ; Banc garde Nav et film. Nouveau module séparé `task_thread_terminal_tests.rs`, publié avant exécution sous poste CPU : vrai refus monthly cap d'un Ledger temporaire, Callback/fournisseur0, vrai ended, metadata et API conversation/verbose puis DOM sans reload et autre tâche du même backend isolée. Aucun reçu fabriqué, aucun quota de campagne modifié. Le libellé attesté est « quota épuisé / spending cap reached » ; la classe monthly_cap ne doit pas être recherchée comme chaîne littérale obligatoire. ACK/ancre/useAnchor préservés.

Premier rouge causal `afba2dab4f` : 0/1/0 en8.62s, `validation-xuvucxp5` ROUGE/nettoyé/restes[]. Reçu ended réel de quota privé, metadata runningfalse, Callback0/Ledger[], API conversation=request seulement, verbose=ended technique ; DOM attend sans motif, autre tâche propre. Preuve PC `archi-task-terminal-quota-first-proof/quota-terminal.json`. Cause confirmée dans la projection et le bandeau binaire, pas de causalité déduite d'un simple cadrage vidéo. Contrôles purs complémentaires publiés avant correctif : fin host identique en deux verbosités, nouvelle demande à horodatage égal révoque la fin courante mais conserve l'histoire, origine host obligatoire, libellé déclaré et notices tardives.

9d9979ffde : contrôles de projection 1/3/0 en0.00s, `validation-ga9ygstp` ROUGE/nettoyé. Correctif borné : reçu host ended projeté comme fin de TOUR visible en deux verbosités, motif exact et libellé/événements de nouvelle demande déclarés dans thread.json ; aucune réussite de tâche inférée. TaskThread consomme ce contrat, distingue fin de tour/attente et garde les réponses périmées hors de la nouvelle page (mécanisme de lectures5d67 réutilisé et clé de contexte). ACK/ancre inchangés. Oracle visuel renforcé : les mots du refus doivent être dans viewport et ancêtres de clipping, pas seulement présents dans DOM.

B4e4d50127 : 9/2/0 en4.43s, `validation-_i1c5a0_` ROUGE/nettoyé. Nouveau témoin quota et quatre invariants verts : motif réel conservé dans API/DOM, mots du refus visibles dans viewport/clipping, état tour terminé, Callback0/Ledger[], autre tâche propre. Les deux rouges sont les oracles historiques exigeant ended caché : attentes actualisées pour le nouveau contrat, ordre des outils/conclusion/fin et absence de doublon contrôlés, pas d'assertion métier effacée. Contrôle DOM étendu au changement de verbosité.

## Qualification Archi disponible, intégration non revendiquée

Tête produit7631cc46d02b14da954de5c9e41680818863e97b :18/0/0 ciblés32.72s (quota réel privé, API/DOM conversation+détaillé, autre tâche, projection, ACK et ancre), F9exact9/9, validation-w4he26_4VERT/nettoyé/restes[]. Aucun fournisseur ni hausse de quota, aucun rejeu concession. Rapport [fin de tour sur quota](../../rag3weaver-archi/04-12-2026/01-fin-de-tour-sur-quota.md), preuves PC25f/manifestea1cdd485f7a9e2c85e3ff2497b379735577900a45a162bf055e0e341ae288968. Le motif reste celui du reçu host, « tour terminé » ne prétend pas tâche réussie ; nouvelle demande révoque la fin courante, historique conservé. Source/branche de test séparées de la démo ; ticket toujours ouvert jusqu'à intégration vérifiée, pas de dépôt ni mouvement de file.
