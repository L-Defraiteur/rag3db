# Stock modifié et fiche visiteur rechargée sur le même backend

Source **faef9ee9659e5f944dab4c1af0ad7dfbe133ff69**, branche
codex/banc-visitor-bindings-04dec, worktreePC
/home/lucied/git_workspaces/banc/04-12-2026-visitor-bindings.
Contrôle isolé **1/0/0,0,24s**, puis une seule reprise locale **1/0/0,33,57s**.
Aucun paiement, déploiement ou dépôt. Les rouges et films précédents restent intacts.

## Référence et contrôle natif acquis

L'en-tête de read.mmd est comparé à query_graph du catalogue déjà accepté
(SelectRecordsNode,%%tool/description/paramfilter/result). Les fiches de lecture
et du graphe neutre d'essai reçoivent nom/description selon ce contrat. Aucun
changement d'entité/stock métier, nœuds, droits ou garde sémantique.

validation-c5o27etqVERT : le contrôle natif isolé écrit réellement CONTROL-ONLY
à100, relit la ligne ; puis écrit12345 et relit la même référence avec le
nouveau prix. Chaque réponse porte un vrai run et processed1. Le reçu historique
valid:false sous200 et les négatifs restent bloqués. Aucun service de modèle :
embarqueur absent explicitement, pas de signal dense qualifié. Ce stock de contrôle
synthétique ne constitue pas un livrable agent.

## Livraison, navigateur et prix du stock jetable

validation-qhrsxwyrVERT, source identique. Les agents scriptés créent
**atelier-vo/7c10a93e0124**, chargent les pièces et livrent la vue et les routes
par declare ciblé, chaque écriture relue exactement via le même nom/backend.
Les callID/SHA écriture/relecture sont corrélés dans le verdict. Le juge API
indépendant passe ses six contrôles, sans imposer le nombre d'étapes.

Instance Backend créée transférée au serveur prototype existant sans réouverture
ni copie. Navigateur neuf **127.0.0.1:35407**, hors7991, sans token admin fourni :

1. recherche inchangée « Je cherche une 430d xDrive Coupe » → réponse BM25,
   références réellement retournées ;
2. filtre prix<12000 →9références, ensemble exact recoupé au CSV indépendant ;
3. ouverture de la première référence de recherche, **VO-00001**, prix**11300€**,
   version430d xDrive Coupe/siteTours recoupés aux pièces ;
4. mutation **du test**, uniquement sur ce stock jetable : mêmes champs/référence,
   prix12345. Le graphe admis rapporte1record, puis une lecture du stock par
   fiche_vo atteste12345 AVANT tout rafraîchissement du navigateur ;
5. clic visiteur **Recharger la fiche** →second GET de la même URL/identité,
   réponse HTTP contenant12345, puis même prix rendu dans la fiche.

Quatre fetch réels200 : recherche/filtre/fiche/fiche rechargée. Les prix avant,
stock relu et réponse HTTP après sont conservés séparément. La mutation n'est
pas attribuée aux agents ; aucune affectation directe de prix dans l'UI. Le juge
compare le prix initial au CSV et le prix après à la lecture indépendante du
stock effectivement modifié. **19 contrôles de rapprochement verts** hors ligne.
Un premier refus du script de rapprochement (cwd absent, cheminCSVrelatif) est
conservé, corrigé en chemin absolu ; aucun rejeu natif/navigateur pour ce point.

## Film HD et fermeture

PC `~/.cache/rag3weaver-build/banc-visitor-stock-final-20261204/visitor-film/`
`2026-12-04-135311-Local_visitor_search_filter_card_from_agent_declarations-faef9ee965.webm`.
ffprobe **1920×1080,25fps,18,12s**. Images export-before.png et export-after.png
inspectées à taille native : référence/prix11300 puis12345 lisibles dans la
fiche. Environ3s de lecture pour page/recherche/filtre/fiche initiale/fiche modifiée.
Durée du film distincte des33,57s du test. Arrêt200/texte«arrêt», join et shutdown
unique du même Backend tousOk, sans panique ; port35407 fermé après le contrôle.

## Limites, défaut restant et suite du ticket

Ce vert est celui du **témoin local scripté**, pas de DeepSeek, d'une publication
ou d'une politique visiteur générale. Recherche BM25 lexicale seulement. Le seuil
12000 laisse les deux hits de recherche visibles ; le filtrage backend est contrôlé
contre les9références du CSV, pas un retrait visible de hit à ce seuil.

**Défaut restant de la vue scriptée, porteur Banc :** le bouton recharge uniquement
la fiche. La liste garde son prix11300 pendant que la fiche montre12345 ; aucune
actualisation de liste ou revalidation du filtre n'est déclenchée. Critère de
correction futur : cohérence de la liste et du filtre après actualisation choisie,
sans inventer de prix côté UI. Aucune correction/reprise de ce défaut ici.
La fiche est encore du JSON brut/métadonnées internes. Le vrai rechargement complet
de page, la présentation métier soignée et l'autorité publique restent distincts,
nonqualifiés par ce clic de relecture de fiche. Ticket parent maintenu ouvert.

Pièces PC : banc-stock-mutation-tools-20261204/mutation-control.json et
banc-visitor-stock-final-20261204/{verdict.json,reconcile.py/log/rc,search-extension,
scripted-actual-evidence,visitor-stock-mutation,visitor-stock-readback-before-reload,
visitor-card-before,visitor-after-reload,visitor-closure,visitor-stop-http,images,
export-probe,film,validation}. Manifestesproof-sha256 propres. Registre inchangéSHA
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01.
Aucun fournisseur/SDK/secret/paiement/exposition/déploiement/dépôt ; niF9global ni
intégration de lot déduits de ce témoin. Aucune modification du stock réel.
