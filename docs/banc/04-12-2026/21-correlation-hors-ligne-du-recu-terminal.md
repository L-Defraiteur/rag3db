# Corrélation hors ligne du reçu terminal

Lecteur corrigé **21a2947302**, branche codex/banc-visitor-bindings-04dec.
Uniquement Python sur transcript conservé ; aucune sonde, scénario, compilation
native, serveur ou fournisseur relancé. Rapport20 et rouge natif4149f1a0cd inchangés.

## Identité et contrat du lecteur

scripts/banc/concession_terminal_receipt.py lit le transcript persistant entier,
pas seulement les messages reçus par le prochain appel modèle. L'identité
combine source de transcript, manifeste de tâche, pas délimité par les occurrences
user persistées, occurrence assistant(index/at_ms), tool_call_id, nom d'outil et
occurrence réponse(index/at_ms). Le step rendu par l'hôte doit correspondre.
Ces limites de pas sont celles de CE transcript ; aucun runID fournisseur ou
identité globale n'est inventé depuis les timestamps. L'ordre des occurrences,
nom/ID uniques et accord succeeded arguments/réponse sont vérifiés.

Une réponse ok:true/succeeded:false signifie appel accepté et échec déclaré.
Elle ne devient ni réussite, ni preuve ended du lancement. Le lecteur donne
successful_closure:false et host_run_ended:NOT_INFERRED_FROM_STEP_RECEIPT.
Les mauvais outils, autrepas, mauvaiscall, absence/duplication et désaccord de
résultat sont refusés explicitement. Les chemins source sont des identités
historiques du reçu, pas des fichiers vivants à rouvrir.

## Rouge puis qualification

Rouge9d78dc9893 :8contrôles joués,7OK/1erreur — recherche dans le seul dernier
pas perd le reçu précédent. Premier correctif950eb9a43c comporte une NameError
(t au lieu de turns[i]) :3OK/5erreurs, log/source/rc conservés séparément.
Correction21a2947302 : **8/8 OK,rc0**, puis lecture du vrai reçu rc0.
Aucun de ces verdicts ne remplace le rouge natif20. Les tests sont des contrôles
de lecture synthétiques identifiés ; la lecture finale porte sur l'artefact réel.

Reçu réel : transcript chats/088825555dab.json, pas1, assistant index3
at_ms1796375562700, réponse index4 at_ms1796375562703, IDshort-failed-closure,
outilstep_done. Arguments succeeded:false ; réponse
`{"item":"","ok":true,"step":1,"succeeded":false}`.
Empreinte de l'entrée conservée :
f1264711f2d3d3a8260dcd4473a1c542daf78406e2901017942d8450856089a4.
La boîte du rapport20 annonce toujours pas suivant ; aucun arrêt réussi déduit.

## Preuves et distinction métier

PC `~/.cache/rag3weaver-build/banc-terminal-reader-offline-20261204` :
red.log/red.rc/red-source, implementation-nameerror.*, green.log/green.rc/
green-source, correlated-receipt.json/read.rc et proof-sha256.txt.
Le vérificateur hors ligne corrigé est livré avec sa CLI et ses contrôles ;
l'ancien vérificateur natif reste celui du rouge historique, non rejoué/modifié.

Disponibilité du contrat visiteur NONQUALIFIÉE : l'ancienne recherche
backend_templates query routes renvoie toujours templates:[], borne de cette
voie seulement. La correction de lecture n'ajoute aucun contrat ni accès.
Attente du constat documentaire ED avant nouvelle sonde. Même ticket, aucun
paiement, secret, extension de droits, film/site/déploiement ou mise en file.
