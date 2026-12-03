# Observer la fin sans inventer un résultat

## Témoin différé local

Rouge fonctionnel f429171a61 :0/1/0,9.53s,rc101. Le CallbackLlm local est
retenu avant sa première réponse. Pendant running=true et sans chat persisté,
le banc annonçait final. Après libération, le vrai outil edit_file écrit
late-report.md, puis step_done et le reçu ended terminent réellement le tour.
Aucun fournisseur, aucune écriture du livrable par le juge.

Correctif6129476518 :1/0/0,9.71s ; raccord au montagef552a1a272 :
**1/0/0,9.97s,rc0**, validation-29cft3kl VERT. Le contrôle vérifie aussi qu'un
hôte non démarré n'est pas déclaré terminé. Une observation finale exige
running=false avant/après lecture ET un reçu ended ; elle conserve le vrai
call_id late-write et le contenu du rapport relu depuis le chemin du reçu de
fusion produit. Pas de chat_state/fabrique ajouté pour observer. Les aperçus
de fichiers sont bornés aux textes md/txt/csv,1Mio, sans chemin caché, traversal
ni lien sortant ; les autres livrables restent dans les reçus de la trace.
L'attestation porte sur cette boucle de tâche, pas une interruption physique
de toute génération ni une reprise durable.

## Raccord du montage, sans nouvelle tentative payante

initial-observation.json garde l'observation à l'échéance UI. Le montage
réutilise la fenêtre de collecte120s déjà présente après le temps de lecture10s
pour attendre la fin attestée et rafraîchir trace/interfaces. Le temps restant
sert aux sondes du juge ; aucune seconde fenêtre120s ni nouveau Scope. Sans
fin attestée, phase=provisional et pas de sonde sur une interface supposée
finale. Le montage payé est compilé avec le témoin local ; il n'est pas rejoué.
Aucun seuil max_tokens/timeout/budget/modèle/prompt changé. Un contrôle de recette
avait refusé `poste cpu 8` avant compilation ; corrigé en `poste cpu --`, log
initial conservé, sans le compter comme rouge fonctionnel.

## Preuves et reprise

PC uniquement : ~/.cache/rag3weaver-build/
banc-concession-observation-delayed-20261203-{red,green,integrated}.
Le dossier integrated contient verdict.json, early-observation.json,
final-observation.json, run.log/rc et proof-manifest.json à liste explicite ;
pas de copie de caches ou d'identifiants. Sources poussées sur
banc/03-12-2026-concession-ide, worktree
/home/lucied/git_workspaces/banc/03-12-2026-concession-ide.
Ticket : ../tickets/2026-12-03-le-banc-snapshotte-un-essai-avant-la-fin-du-modele.md.

## Avant un éventuel deuxième essai réel

Cette correction améliore l'observation, PAS le parcours de l'agent : elle ne
justifie pas à elle seule une chance différente de réussite. Premier essai,
film,trace,rouge et coût0.03420102USD conservés ; aucun deuxième payé lancé.
Le diagnostic Archi17/18 distingue limite8192/length et expiration d'admission
racine120s de l'arrêt physique, sans réparationJSON ni hausse de seuil.

Un éventuel nouveau parcours doit avoir sa justification propre et une preuve
hors ligne : changement effectif des capacités/aide générique réellement
accessibles, ou correction d'infrastructure démontrée. La simple possibilité
TS déjà qualifiée ne prouve pas sa découverte spontanée. Le tokenizer absent
du HOME privé reste ticketé ; aucune correction de ce défaut n'est prétendue
ici. Mêmes gardes modèle, Ledger commun, budget disponible et captureHD prête
avant tout fournisseur ; aucune autorisation de dépenser déduite d'un vert
local. Archi et TTY restent libres de ce lot d'observation.
