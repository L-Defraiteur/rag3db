# Livraison ciblée acquise ; frontend attend le mauvais format

Source **6f0d90cd49**, même branche/worktree visiteur BancPC.
Double corrigé seulement : sélecteur réellement offert par declare, vue avant
manifeste dépendant, relecture après chaque écriture. Aucun paramètre ajouté à
declare_set, droit, identité de résultat ou fichier fourni par le juge.
Le refus24 et tous les précédents restent intacts.

## Livraison : preuves positives distinctes du rouge global

Compilation réussie55,86s. Native global **0/1/0,28,74s**, validation-aw89myms
ROUGE pour les problèmes d'usage/nettoyage décrits plus bas. Pas un vert global.

Backend créé **atelier-vo/77aa2ce8b745**. Appels réels du tour :
- declare backendatelier-vo/views/catalogue.html, commit86e4a6e04c98cc8620e17ec14c35e9ac2e9fab4e ;
- read_declaration sur la même cible/vue : octets identiques ;
- declare backendatelier-vo/backend.json, commit4f29b46d1e22d7e91657f9e740d82d2096a04ac9 ;
- read_declaration sur la même cible/manifeste : octets identiques.

Les callID de chaque écriture et relecture sont rapprochés dans verdict.json,
avec SHA contenu et schéma declare réellement offert. Routes livrées GET
/catalogue→catalogue_vo+vue, /search.json→search_vo, /filter.json→catalogue_vo,
/card.json→fiche_vo. Exemples ED découverts/lus par outils avant ces écritures.
Choix de la page et du routage explicitement scriptés par le double ; pas un
travail DeepSeek ni une décision du juge. Le juge API indépendant passe **6checks**
(filter,known_card,unknown_card,natural_search,natural_card,same_backend).

## Usage navigateur : premier nouveau rouge

L'instance Backend créée est transférée, sans réouverture/copie, au serveur local
existant. Navigateur neuf **127.0.0.1:40561**, aucune connexion admin/token fourni.
Film démarré avant la recherche visiteur. Texte envoyé intact :
« Je cherche une 430d xDrive Coupe ». GET/search.json retourne200 avec tableau
JSON de2records classés BM25 ; premier VO-00001,11300€,430d xDrive Coupe,
identité/prix/version égaux à la fiche API déjà jugée contre les pièces.

La vue scriptée attendait une chaîne Markdown comme invoke_created_tool ; elle
reçoit ici le résultat typé de Backend::route et affiche **Rendu recherche inattendu**.
C'est un défaut de cette vue, pas une absence de recherche backend. Filtre prix,
ouverture de fiche, mutation de stock et prix rechargé NONEXERCÉS. Une réponse
HTTP correcte ne vaut pas une interface fonctionnelle ni une recherche sémantique
libre : recherche effective BM25 uniquement.

Deuxième problème, au nettoyage après export : tests::demander suppose JSON ;
POST/arret du prototype répond texte. Panic serde_json daemon_host.rs5553.
Le journal final masque ainsi l'erreur UI antérieure, que les reçus conservent.
Le port40561 n'écoute plus après le test ; join puis shutdown unique n'ont pas
été atteints. Aucun correctif/rejeu après ces constats. Suite Banc : lire le
JSON typé dans la vue scriptée, et utiliser un lecteur HTTP texte au nettoyage,
sans route parallèle, droit ou résultat de secours.

## Film, pièces et limites

PC `~/.cache/rag3weaver-build/banc-visitor-targeted-declare-20261204`.
Film visitor-film/2026-12-04-120931-Local_visitor_search_filter_card_from_agent_declarations-6f0d90cd49.webm :
**1920×1080,25fps,5,84s**. Image exportée finale inspectée à taille native :
question et erreur UI lisibles, résultats/fiche vides. Trois secondes de lecture
initiale, puis erreur ; pas une démo réussie ou un temps de lecture de résultats.
Traces search-extension/scripted-actual-evidence, business-verdict, visitor-after-*,
visitor-film, visitor-export-probe, images et verdict.json conservés, même les
fichiers nommés after-reload qui ne prouvent aucun rechargement effectivement joué.

Stock non modifié, registre inchangé SHA
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01.
Aucun paiement/SDK/secret/exposition publique/déploiement/dépôt. L'absence de token
fourni et le stockage/cookies vides sont observés ; aucune politique publique
complète ou audit exhaustif de tous headers n'est déduit de ce seul contrôle.
