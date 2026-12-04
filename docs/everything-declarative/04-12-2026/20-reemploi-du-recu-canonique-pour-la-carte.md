# Réemploi du reçu canonique pour la carte — proposition à valider

## Sources effectivement relues

Reçu Recherche relu aux pins documentaires **39966124492f91875c3e4b2efd2238474d099b1f** et **68069fef797d15181d88a2a42ed93264fdef5f58** ; candidat produit cité **b5b19ed340**. Le second rapport indique cinq juges ciblés verts sous un ELF, pas F9/union/intégration. La réserve SCP sans utilisateur reste à Recherche. Le candidat b5b19ed340 n'est **pas ancêtre** de notre base actuelle ; aucun de ses fichiers n'a été importé ici.

Notre point de départ demeure le rouge visuel réel du rapport 19 : source9c9da952b3, 0/1/0/4,05s, carte en phase vecteurs sans racine, reçu et film conservés. Depuis, uniquement documentation : aucun nouveau run, correction UI, calcul Git, import ou dépôt.

## Champs et frontière sémantique

Le producteur canonique `worktrees.rs::target_receipt(hote, manifest, root, id)` rend :

| Champ | Sens à préserver |
| --- | --- |
| context.target.kind = backend et context.target.id | Référence du backend réellement ciblé ; chaîne opaque, pas le titre ni une autorisation supplémentaire. Ce reçu ne prouve pas à lui seul un registre de handles détenus/révocables. |
| label | Libellé humain désambiguïsé du manifeste inscrit. Ne pas s'en servir comme clé de résolution. |
| root | Racine canonique de l'occurrence source déjà autorisée ; pas manifeste, base, cwd ou Git common-dir. |
| git.remote | Identité distante assainie, facultative ; jamais URL brute ni identifiants. |
| git.branch | Branche observée, facultative ; absente notamment en HEAD détachée. |
| git.commit | Commit observé facultatif ; peut être abrégé à l'affichage, sans nouvelle commande Git. |
| index | État lu par le producteur ; **pas l'identité figée** et pas la phase/les compteurs à réinventer côté UI. |

`git` est null hors Git ; un Git local peut avoir remote:null et une branche ; une HEAD détachée peut avoir branch:null et commit renseigné. La projection ne doit pas transformer un inconnu/absent en valeur inventée. React affichera les données comme texte, sans suivre un lien de transport ni tirer une autorité de la racine affichée.

## Point de raccord proposé — aucune application sans accord

Recherche garde le producteur target_receipt, public_remote, la résolution canonique et le choix de root/label/id. Proposition à lui faire valider : réemployer **le même objet produit**, en extraire l'identité immuable label/root/context.target/git et la transmettre au composant index_progress ; ne pas recopier l'algorithme Git dans carte_si_avance ou dans le client. Le nom du nouveau champ de carte reste à fixer avec lui.

Attention d'ordre relevée dans son pin : attach_with compose encore ui via carte_si_avance, puis appelle target_receipt pour le texte. Le raccord doit partager le reçu effectivement capturé ; appeler deux fois le producteur pourrait observer deux branches distinctes. La capture observée au lancement doit être explicitée par le propriétaire, pas remplacée ici par une seconde lecture Git. Les propriétés progression/verdict évoluent séparément.

Pour le tour déjà journalisé, la carte doit garder cet instantané dans le résultat ui qui est relu après rechargement. **Point restant à arrêter :** show_progress produit aussi des cartes ; comment retrouve-t-il l'identité de CET index si la branche a changé depuis ? Le code relu du lancement transmet déjà worktree/depot/branche au suiveur, mais ce n'est pas le reçu canonique complet. ED ne modifie pas lancer_sur, suivre_le_premier_index, le destinataire ni le protocole de notification pour résoudre ce point. Coordination avec Recherche/Archi nécessaire avant raccord partagé ; aucun nouveau registre proposé par défaut.

## Fichiers et réservations proposées au relais C7

- **Recherche** conserve worktrees.rs::target_receipt/public_remote, attach_with pour résolution/admission/autorité, code_tree.rs et les métadonnées canoniques. Le cas SCP sans utilisateur est son défaut distinct ; ne pas tenter un assainissement ED concurrent.
- **Archi** conserve lancer_sur/suivre_le_premier_index et destinataire/réveil ; aucune édition concurrente ED sur ces fonctions.
- **ED, après accord seulement** : petit point de transport du reçu dans carte_si_avance/appelants expressément convenus, `ui/ide/lib/host.ts::UiComposant`, `ui/ide/src/components/UiDuTour.tsx::CarteAvancement`, bundle canonique depuis les sources composées et témoins d'identité.
- **TTY** conserve projection terminal du même reçu, sans second catalogue ni calcul Git.

État d'accord : le relais C7 confirme la forme du reçu et demande de ne pas présumer son intégration. Le fil Recherche indique qu'il prépare les champs et une demande de transmission, mais **aucune validation publiée du point de raccord/fichiers proposés n'a été observée**. Nous n'assimilons pas la lecture du contrat à cet accord. Ce rapport sert de support au relais, sans modification partagée.

## Dépendance précise et première action après accord

Obtenir le pin compatible du producteur, le nom/forme convenus du champ de carte et l'accord sur le partage de l'instantané entre l'attache et les cartes ultérieures ; confirmer les réservations ci-dessus. Ensuite seulement composition sur branche propre, raccord reçu/projection IDE sans nouveau calcul Git, et même témoin jetable une fois, arrêt au premier nouveau rouge. Aucun F9, dépôt, suiveur modifié, observateur, données Sairen ou fournisseur réel. Les contrats showMenu/call_shortcut et navigation restent hors de ce raccord.
