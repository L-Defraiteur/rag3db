# Rejouer la normalisation déclarée sur copie

- **État** : en cours — compatibilité isolée qualifiée sur relectures Banc ; verdict métier et parcours chez Banc
- **Famille** : produit
- **Gravité** : preuve de généralisation absente sans règle persistée rejouable
- **Atteignable en service** : oui, construction d’un catalogue depuis un export
- **Touche rag3weaver** : oui, exécuteur natif test-only et preuves de normalisation
- **Pour** : tty (exécution), Banc (oracle métier et livraison réelle)
- **Signalé par** : Lucie via Banc, 3 décembre

## Contrat et frontière

Banc demande un exécuteur natif réutilisable, sans modèle ni règle injectée par
le juge. Le témoin concession historique fournit sa transformation inline ; il
ne déclare pas de normaliseur nommé. Ne pas reconstruire ce livrable absent.
Banc garde le juge métier et le lancement réel ; TTY garde ce module de contrôle.

## Incréments autorisés

1. Inspection des octets de déclaration, SHA exact et entrée nommée ; ABSENT si
   aucune entrée n'est annoncée. Aucun stockage ouvert dans ce cas.
2. Contrôle synthétique explicitement identifié : déclaration persistée,
   copie privée, base neuve, graphe nommé, données inédites HT/TTC/inconnu,
   SHA inchangés. Aucun artefact fourni aux modèles.
3. Négatif mémorisant le stock original : ancien attendu satisfait, nouveaux
   identifiants/prix refusés par le même oracle métier indépendant.

L'exécuteur ne fabrique pas de reçus agent declare/read_declaration. Ses lectures
et appels natifs sont distingués ; un futur bundle réel doit fournir les reçus
observés par Banc. Aucun snapshot DB réel n'est disponible aujourd'hui.

## Reprendre

Reprise actuelle : e43487cf4e, 7/0/0 natifs, validation-rr1ogmpy VERT ;
relectures Banc inchangées rejouées sur copie sans modèle. Rapport du 4 décembre
01-compatibilite-du-rejeu-isole.md ; orchestration relaie à Banc. Les pins du
3 décembre ci-dessous restent historiques, aucun parcours réel n'est déduit.

PC : /home/lucied/git_workspaces/tty/21-11-2026-tty-card ; branche
cx-tty-concession-capture-helper-03dec. Référence historique 3bdbd11ad6 conservée.
Contrôles qualifiés sur e275ef81db1bfe25ae7de48d0b39ac9e95d33c69 : 5/0/0 natifs, validation-awmyu2da VERT. Les quatre contrôles initiaux f18e19c865 sont conservés sans changement. Preuves uniquement PC sous
~/.cache/rag3weaver-build/journaux-tty/2026-12-03-concession.


## Verdict et suite

Incréments de contrôle réalisés : ABSENT, positif synthétique persisté sur copie,
mémo rejeté sur inédit, refus de services/chemins extérieurs avant ouverture.
Voir ../03-12-2026/05-rejeu-natif-de-la-normalisation.md pour API, SHA et tous les
rouges préservés. Aucun vert de normalisation agent ou de persistance Ruche.
Ticket reste ouvert pour le bundle réellement livré, ses reçus agents et la
qualification de sa capacité exacte avec Banc. Aucun fournisseur lancé.

## Complément : même schéma documentaire et vrai stock d'origine

Les trois lignes {ref,base,prix} précédentes sont un schéma synthétique ; le
mémo OLD/120 ne prouve rien sur les quatorze annonces d'origine. Ces quatre
contrôles restent conservés avec cette borne. Complément demandé par Banc :
lecture native du XLSX, trois clones ne changeant que Réf/Prix, réemploi du
TRANSFORM historique inchangé et de ses constantes persistées dans un contrôle.
Le mémo doit conserver les quatorze sorties du stock d'origine validées contre
ses données attendues, puis échouer sur les trois références/prix inédits.
Aucun de ces artefacts n'est fourni aux modèles ou présenté comme agent_write.
Le runner reste inchangé et ne reconstruit aucune règle pour un vrai livrable.


Complément réalisé : schéma du XLSX lu nativement, trois clones Réf/Prix seuls,
TRANSFORM historique inchangé persisté pour contrôle, mémo des quatorze sorties
passe les attendus d'origine (quatorze refs/prix/énergies et filtre six réponses)
puis échoue sur les inédits. Reçus et SHA dans le rapport05, uniquement sur PC.
Ce contrôle ne qualifie ni auteur agent, ni livraison réelle, ni parcours IDE.

## 4 décembre : compatibilité du manifeste effectivement créé

Banc 2a2f60e5e57f1cc8a9d588d75dd42dd5642cd5b3, rapport9828563a2b :
les vrais declare/read et l'arrêt du double sont attestés, mais notre exécuteur
refuse avant ouverture declarations=auto et vector_extension=vector. Le catalogue
graph_runs du gabarit public est également plus large que les nœuds purs joués.
Diagnostic autorisé : admettre seulement ces valeurs identifiées, sans modifier
le livrable ni ouvrir une capacité exécutée supplémentaire. Un chemin d'extension,
un mode inconnu, un catalogue inconnu ou un graphe actif non pur doivent rester
refusés avant ouverture. Conserver les reçus privés PC et ne pas rejouer le parcours
agent ; aucun modèle, nouveau runner, dépôt ou plafond augmenté.


Verdict du 4 décembre : declarations=auto et vector_extension=vector admis sans
modifier le livrable ; catalogue public exact reconnu mais nœuds actifs toujours
limités à ValueNode/RhaiNode. Négatifs explicites verts avant ouverture. Rejeu
privé observé : trois lignes, zéro modèle, runID et SHA intacts. Aucun acteur
relancé. Les vrais reçus agent restent dans la provenance Banc, aucun ID inventé.
Ticket maintenu en cours pour la suite du parcours/verdict métier portée Banc.
