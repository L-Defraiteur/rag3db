# Conclusion XLSX : correction du seul oracle — 4 décembre

## Résultat

Huit contrôles Python hors ligne réussis, rc0, sur le reçu réel conservé du rapport36. Conclusion visible et clôture acceptée vérifiées séparément. Aucun rejeu métier, navigateur, appel modèle, build, modification runtime ou dépôt en file.

Le verdict natif historique reste ROUGE 0/1/0 et le film14 reste inchangé. Le résultat présent est une vérification des preuves déjà capturées, pas un nouveau vert natif.

## Critère corrigé

Le composant TaskThread Conclusion rend le résumé `head`, le texte source (sr-only) et « le compte rendu ». Il ne rend pas le nom technique step_done. Le reçu `terminal-proof.json` conserve innerText, pas le sous-arbre DOM avec ses sélecteurs : nous vérifions donc une séquence de lignes entières, dans l'ordre acteur / résumé effectif `done` de la boîte / texte source effectif / libellé de compte rendu. Le résumé visible a aussi été inspecté dans l'image exportée au rapport36. Cette vérification ne prétend pas retrouver rétroactivement un attribut data-conclusion non enregistré.

Seule la dernière assertion du témoin Rust est remplacée par ce critère ; ses contrôles de cellule, titre utilisateur, ended, un seul step_done et deux générations restent intacts. Le Rust modifié n'a pas été recompilé ni rejoué dans cette passe. Vérificateur exécutable de la même règle sur les preuves : `docs/banc/outils/verifier_conclusion_xlsx.py`.

## Contrôles indépendants et négatifs

- Reçu réel : conclusion visible.
- Même reçu dérivé sans la conclusion, cellule et fin acceptée conservées : visibilité refusée, clôture toujours acceptée.
- Le mot step_done seul : visibilité refusée.
- Clôture acceptée réelle : step_done succeeded:true sans restant, puis ended du host « fait sans plan », même tâche et ordre temporel, running=false.
- Conclusion présente mais ended absent : clôture refusée.
- succeeded:false : clôture réussie refusée.
- Arrêt de sûreté à la place du motif de fin réussi : refusé.
- ended d'une autre tâche : refusé.

Les mutations négatives portent uniquement sur des copies en mémoire du reçu, jamais sur les fichiers historiques ou le produit.

## Preuves et reprise

Entrée PC : `/home/lucied/.cache/rag3weaver-build/banc-arrival-reader-terminal-green-20261204/terminal-proof.json`, SHA `e357906759eaee8035ceb2b113910018dee7f0a389545db32f30809c6c20b4ad`.

Sortie indépendante : `/home/lucied/.cache/rag3weaver-build/banc-arrival-reader-conclusion-offline-20261204/{verdict.json,controls.log,rc,historical-integrity.json}`. Intégrité contre l'index antérieur vérifiée pour reçu, log natif, verdict historique, image exportée et film.json ; film14 vérifié contre son SHA de copie. Aucun fichier antérieur réécrit.

Commande réellement exécutée depuis le worktree PC : `python3 docs/banc/outils/verifier_conclusion_xlsx.py /home/lucied/.cache/rag3weaver-build/banc-arrival-reader-terminal-green-20261204/terminal-proof.json --output /home/lucied/.cache/rag3weaver-build/banc-arrival-reader-conclusion-offline-20261204/verdict.json`.

Worktree `/home/lucied/git_workspaces/banc/04-12-2026-arrival-reader-hd`, branche `codex/banc-arrival-reader-hd-04dec`. Pas de commande active ni verrou runtime ajouté. Les preuves suffisent au contrôle textuel demandé ; une preuve structurelle de sélecteur demanderait une nouvelle capture, non nécessaire et non effectuée ici. Pas de nouvelle mission ni de fournisseur déduits.
