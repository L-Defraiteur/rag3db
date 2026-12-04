# Un arrêt de tour visible dans le fil

## Résultat

Source qualifiée `7631cc46d02b14da954de5c9e41680818863e97b`, branche `cx-archi-task-terminal-quota-04dec-r1`, WT PC `/home/lucied/git_workspaces/archi/04-12-2026-task-terminal-quota`. Base exacte `993f083a7eb892294779c417e8a9828a1607cad5`, produit identique4077 au départ. [Ticket Banc ouvert](../../banc/tickets/2026-12-04-le-fil-concession-ne-montre-pas-l-arret-sur-quota.md).

Le vrai refus du Ledger privé produit un reçu host `ended`. La projection commune le rend visible dans les deux verbosités avec ID et motif originaux, et expose la fin courante du tour. La déclaration `teammate/thread.json` porte le libellé et les événements de nouvelle demande qui révoquent cette fin courante ; la ligne historique reste consultable. L'IDE affiche « tour terminé » et le motif au lieu d'une attente muette. Cela n'affirme ni réussite, ni clôture métier de la tâche. Aucune classification de l'erreur par recherche du mot quota.

La vue protège aussi ses lectures asynchrones par génération et contexte backend/tâche/verbosité : mécanisme de5d67 réutilisé. ACK et ancre/useAnchor préservés, pas de modification Navigateur/film/fabriques Banc. ED et Banc ont confirmé les fichiers libres avant le diff.

## Rouge puis vert

- afba2dab4f : 0/1/0,8.62s, validation-xuvucxp5. Refus réel, Callback0/Ledger[], API conversation sans ended ; DOM attend sans motif. Première preuve causale conservée.
- 9d9979ffde : invariants purs1/3/0,0.00s, validation-ga9ygstp, avant correction.
- b4e4d50127 :9/2/0,4.43s, validation-_i1c5a0_. Nouveau témoin et quatre invariants verts ; deux anciens oracles exigeaient ended caché. Attentes adaptées au nouveau contrat sans supprimer ordre, conclusion ni contrôle de doublon.
- 79c9a0b6be :11/0/0,2.26s, validation-5zijv8dl. Puis oracle détaillé renforcé : attendre réellement host_instruction de la projection verbose, pas seulement la bascule de l'attribut UI.
- **7631cc46d0 :18/0/0,32.72s**, aucun ignoré : quota natif/browser, dix contrôles de projection, trois ACK, un mailbox tardif, trois ancre. Puis **CHECK_FEATURES VERT9/9**, même tête, arbre propre. Confinement **validation-w4he26_4 VERT**, nettoyé/restes[].

Le témoin monte le vrai fil avant l'appel ; Ledger temporaire avec une borne synthétique minuscule refuse avant Callback/fournisseur. Il attend le vrai ended puis recoupe mailbox→API conversation/verbose→DOM vivant, sans reload pour masquer la course. Les mots « spending cap reached » doivent être dans viewport et ancêtres de clipping, pas seulement présents dans DOM. État running=false/terminal=true, aucun step_done de réussite inventé. Changement de verbosité conserve exactement une fin visible ; autre tâche du même backend sans reçu ni motif de quota. Contrôles purs : ordre mailbox même à timestamps égaux, nouvelle demande révoquant la fin courante, origine host obligatoire, notice tardive conservant le motif.

## Preuves et limites

PC exclusivement : `/home/lucied/.cache/rag3weaver-build/archi-task-terminal-quota-proofs-v1`,25 fichiers/555370octets avant manifeste et reçu de rehash. Manifeste SHA256 `a1cdd485f7a9e2c85e3ff2497b379735577900a45a162bf055e0e341ae288968`,25 réhashs concordants. Journaux rouges, JSON API/DOM, script exact, F9 et reçu final conservés. Original du deuxième essai Banc non modifié ; le texte atteste « quota épuisé / spending cap reached », monthly_cap est une classe, pas une chaîne obligatoire.

Aucun fournisseur, credential, essai concession, hausse de plafond, modèle réel, mouvement de file ou dépôt. Pas de preuve de la lib/navigateur entiers transférée depuis ces ciblés. Le prototype qualifie une fin de TOUR host, pas une annulation physique ni un enfant persistant. Ticket ouvert jusqu'à intégration et ascendance vérifiées.

## Reprendre

La tête produit est gelée ; ne pas refaire les preuves pour transmettre. Banc peut composer7631 sur sa branche de test séparée en préservant ses fixtures et films ; tout conflit ou rouge nouveau doit être diagnostiqué. Rapport/preuves sur branche `cx-archi-task-terminal-quota-proofs-04dec-r1`, WT PC suffixe `-proofs`. Aucun travail sur tablette.
