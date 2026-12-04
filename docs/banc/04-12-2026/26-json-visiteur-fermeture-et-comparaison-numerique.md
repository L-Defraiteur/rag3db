# JSON visiteur, fermeture attestée ; comparaison numérique rouge

Source **236b1414d6**, même branche/worktree visiteur BancPC.
Film et trace du premier rendu rouge25 intacts. Un seul nouveau parcours local,
après contrôles isolés, aucun paiement/SDK/déploiement/dépôt.

## Deux frontières corrigées et contrôlées

Le code de la vue scriptée isole searchRows pour le résultat JSON typé des routes.
Rouge2be4eb8f81 sur le vrai visitor-after-search du rapport25 ; correctif236b :
**8/8 contrôles Node verts** (tableau réel intact/ordre, absence de mutation,
chaîne Markdown refusée ici, mauvais wrapper, identité absente/vide/dupliquée,
tableau vide). Les données attendues ne sont pas fournies à la vue. La recherche
supprime sa lecture filtre auxiliaire initiale, inutile puisque les records sont
déjà rendus par la recherche ; le filtre utilisateur reste un vrai appel backend.
Aucun changement du Markdown ou du parseur des outils de tâche.

Le corps historique HTTP/arret n'était pas sauvegardé : ne pas prétendre avoir
relu ses octets. Contrat source serve.rs=texte « arrêt » ; contrôle isolé
plain_stop_reply_is_text_not_task_json **1/0/0,0,00s**,validation-0z4ci_wyVERT,
refus JSON et mauvais statut. La nouvelle reprise capture le vrai corps reçu.
LocalOwner garantit arrêt texte, join puis reprise unique/shutdown du même Backend,
et reçu de fermeture même en panique ; aucun backend rouvert/copier ou droit changé.

## Livraison et usage observés, verdict global rouge

Native236b : **0/1/0,26,19s**,validation-pd5dkc5nROUGE. Backend créé
**atelier-vo/61ccaa25b084**, mêmes outils de déclaration ciblés et relectures,
juge API6verts. Navigateur neuf local, film avant requête, puis :

- recherche inchangée « Je cherche une 430d xDrive Coupe »,200/BM25,
  deux résultats classés VO-00001 puisVO-00022 ;
- vrai filtre prix<12000,200 :9références, ensemble/prix exactement égaux au
  CSV indépendant annonces.csv ; vue=intersection de ces résultats avec les
  références de recherche. Ce seuil ne retire aucun des2hits recherchés :
  on prouve le filtrage backend et sa composition, pas un retrait visible ici ;
- clic première annonce puis vraie route fiche,200 : VO-00001,11300€,430d
  xDrive Coupe,Tours ; référence/prix/version/site recoupés hors ligne au CSV
  indépendant, sans reconstruire ni injecter d'identité côté agent/visiteur.

Premier nouveau rouge : assert serde_json::Value compare Number(11300) issu du
navigateur à Number(11300.0) du reçu API et refuse la représentation, pas le prix.
La comparaison décimale exacte hors ligne égale les deux et le CSV, sans tolérance.
**Le test natif reste rouge** ; cette relecture ne le verdit pas. Aucun correctif
numérique/rejeu après ce constat. Stock NONMODIFIÉ, rechargement NONEXÉCUTÉ.

## Film et fermeture même en échec

Film : visitor-film/2026-12-04-123306-Local_visitor_search_filter_card_from_agent_declarations-236b1414d6.webm,
**1920×1080,25fps,14,76s**. Export automatique lors de panique ; images extraites,
image finale inspectée native : demande/prix/résultats et fiche lisibles.
3s chacune pageinitiale/recherche/filtre/fiche. La fiche est encore du JSON brut
avec métadonnées internes : limite de présentation, pas site fini déclaré.

Preuve réelle visitor-stop-http.json :200,body_text « arrêt », sans token admin.
visitor-closure.json : during_panic:true,stopOk,joinedOk,unique_backend_shutdownOk,
same_instance_no_reopen:true. La nouvelle fermeture ne masque plus l'erreur utile.
Aucun prix rechargé ou politique publique générale ne se déduit de ces reçus.

## Pièces et prochaine frontière

PC `~/.cache/rag3weaver-build/banc-visitor-{format-controls,stop-text-controls,json-site}-20261204`.
JSON de tous les appels UI, état/trace agent, sixchecksAPI, verdict.json, film,
export-probe/images et manifestes conservés. Le vérificateur hors ligne du dernier
dossier garde CSVsha, ensembles filtre exacts et distinction représentation/prix.

Banc : corriger ensuite seulement le comparateur numérique du harnais avec des
contrôles int/float/nul/texte distincts, sans tolérance ou coercition métier ;
puis qualifier mutation et rechargement dans une reprise justifiée. Pas fait ici.
Anciennes preuves inchangées ; registreSHA identique
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01.
Aucun paiement, secret/ADC, exposition publique, nouveau droit, dépôt ou déploiement.
