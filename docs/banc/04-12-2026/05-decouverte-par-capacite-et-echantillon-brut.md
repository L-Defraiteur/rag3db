# Gabarit découvert par capacité et ligne brute atteinte

## Résultat, sans masquer les rouges du conducteur

Composition exécutée **8f33d6fc89** avec ED9050af69c0 : chemin API atteint
jusqu'à describe_document puis document_range, choisis dans les contrats réels.
Deux rangées brutes et12colonnes physiques liées à la même empreinte du XLSX
sont conservées. Pas de source interne, gabarit/lecteur ou réponse métier
fourni au conducteur, pas de backend de référence ou catalogue parallèle.

Le témoin natif reste **ROUGE0/1/0,2.32s,Cargo101/enveloppe1**,
validation-1hh14gez ROUGE/restes[]/nettoyétrue. Son vérificateur cherchait columns
dans la réponse de plage ; les colonnes sont dans la description précédente.
Ce rouge de vérification ne prouve pas une absence de données ou de droit produit.
L'analyse hors ligne recoupe les réponses, sans réécrire le verdict natif ni
réinjecter de verdict dans le produit. Aucun autre rejeu après ce constat.

Limite distincte : le lecteur prend le bandeau comme entête. Les véritables
libellés sont VISIBLES dans la première rangée brute retournée, mais ne sont pas
restitués comme noms de champs par ce réglage par défaut. Pas de normalisation
ou de reconnaissance d'entête métier déclarée réussie.

## Composition et delta public

WT neuf PC : /home/lucied/git_workspaces/banc/04-12-2026-template-capacity,
branche codex/banc-template-capacity-04dec, basea3e964f803 préservée. TémoinED
9589ee081c et produitaa73528da1 repris ; garde cfg du code_tree de9050af69c0
reprise seule, sans écraser les notes du parent. Commits de composition :
8e2999acc7,05c463e09c,11c1f2da58. Anciens routage/provenance et raccord du catalogue
créé d5f6 restent conservés ; pas de remplacement de fichiers entiers.
Les29/0/0 et F9ED ne sont pas prêtés à l'union.

Catalogue initial **42**, pas41exigés artificiellement : backend_templates
ajouté ; description create_backend changée pour pointer vers la découverte,
paramètres de création inchangés ;40autres anciennes définitions strictement
égales à la capture réelle. Après création,47outils avec sélecteur réellement
offert. Lecture des contrats et appel sur le seul backend créé de la tâche.

## Trace courte réellement jouée

1. list_files(depth=all) trouve la pièce ; backend_templates(query=document)
   cherche la CAPACITÉ dans la même source livrée que create_backend.
2. Réponse code/donnees : manifestes et README lus PAR L'OUTIL public. Le format
   XLSX est tiré du chemin réellement listé ; le contrat qui documente ce format
   est choisi. Le nom donnees vient de la réponse, pas d'un littéral du conducteur.
3. create_backend de ce gabarit et copie réelle de la pièce ; nom arbitraire
   public-format-probe. read_declaration du contrat créé avec backend choisi
   dans l'enum du catalogue rafraîchi, chemin dérivé du manifest retourné.
4. Métadonnées de lecture choisies parmi les outils dont path et enum backend
   autorisent cette cible, à partir de leur description et signature. Le nom
   obtenu est describe_document. Son contrat dit que les chemins relatifs sont
   sous files/ par défaut : le chemin renvoyé files/<pièce> est rendu relatif
   à cette frontière, sans accès hors périmètre ni reprise après refus de chemin.
5. La description retourne l'empreinte et la feuille Stock VO. Le lecteur borné
   offert choisi est document_range ; sheet provient des métadonnées, start0/
   limit2 des arguments publics, pas un nom de feuille ou une ligne attendue injectés.
6. Réponse brute : row1 contient les libellés, row2 une donnée ;12clés par rangée,
   toutes liées aux12colonnes de la description. Le contrôle clôt avec false à
   cause de son assertion de format ; ce false n'est pas remplacé par le juge.

11appels appariés, dont clôture ;7générations de callbacks LOCAUX dans le même
Agent/Etanche/DealerFixture TTY. Ce contrôle n'est pas une découverte autonome
par modèle réel. Pas de nouvel exécuteur, schéma métier ou répertoire de gabarits
parallèle, aucune déclaration d'entité/ingestion personnalisée.

## Première passe et diagnostic conservés

Source2350668d9e :0/1/0,2.25s,validation-vlhnswec ROUGE/nettoyé/restes[].
Le conducteur avait pris le mot documentation de backend_templates pour une
capacité de lecture documentaire, et ajouté backend hors de son schema.
Refus correct «unknown argument or non-string backend», pas un défaut ED.
Cette passe est conservée dans un dossier distinct.

Correction du TEST, pas du runtime : exiger un sélecteur backend dont l'enum
contient la cible autorisée, avec path et signature de lecture. Aucun nom de
lecteur imposé ; la seconde passe est donc discriminante après diagnostic,
pas un rejeu identique aveugle. Elle atteint les vrais lecteurs, puis échoue
sur l'hypothèse trop étroite de son vérificateur de colonnes.

## Ce que montre réellement le document

describe_document et document_range donnent le même SHA256
b883ce6314e7cb49bce54e29b9bf25a4b281f4edb5c00277f87866d3dcfbe52e,
identique à la pièce donnée. La revue vérifie les12colonnes et les ensembles de
clés des2rangées, sans noms de réponse attendus fournis à l'agent.
Exemples observés, non prédéfinis :

| Colonne physique rendue | row1, libellé visible | row2, donnée brute |
| --- | --- | --- |
| Export Stock VO — généré le 28/11/2026 — ne pas modifier les colonnes | Réf | VO-00018 |
| column 2 | Marque | MINI |
| column 3 | Modèle | mini |

Le bandeau a été retenu comme entête, d'où column2…column12. Les libellés
Réf/Marque/Modèle/etc. sont dans les cellules de row1, pas dans les noms de
champs produits. La revue ne renomme pas les champs du produit et n'invente
ni conversion HT/TTC, ni énergie, ni normaliseur. «Ligne/colonnes physiques
atteintes» et «entête métier correctement reconnu» restent deux qualifications.

## Reprise et preuves

Prochain correctif du conducteur à qualifier séparément : relier les valeurs
de plage aux colonnes du contrat de description, sans attendre Range.columns ;
puis traiter explicitement la distinction entre bandeau/ligne d'entête et données
à partir des contrats rendus. Aucun nouveau payé/hausse de cap ou droit implicite.
Aucun patch ED supplémentaire n'est justifié par les deux erreurs de ce conducteur.

PC : R/banc-template-capacity-20261204 (premier rouge),
R/banc-template-capacity-targeted-20261204 (seconde passe et revue).
capacity-discovery.json garde tous les catalogues/réponses, tool-receipts.json
les appels appariés, offline-sample-review.json les vérifications indépendantes,
composition.json le delta et verdict.json les limites. Manifeste combiné26pièces
SHA256 **6f42a5793d84c91e1e82e39f92ae74b5a5688c28590329c05f50b02afb7ad662**.
Tous les tmp/HOME/caches/identifiants exclus. Aucun contact autre fil, fournisseur,
troisième tentative, dépôt en file ou modification UI/Nav/film.
