# Choix corrélé depuis le TTY, association relue

## Verdict du 5 décembre

Source composée **94cbaf03d2f0b911a76c4cb7b23be3224e3e191a**, branche
codex/tty-project-graph-client-05dec, parent hôte qualifié
506f735d22a20d653215e8eb20d7a7b916227180.
Le ciblé graph_project_choice_from_the_real_tty_is_persisted_and_reread passe
**1/0/0 en6,38s**, validation-i2fdugte VERT0/restes[]/nettoyétrue.

Parcours synthétique réellement exercé par UN client riche sous PTY :
demande clavier → question du gabarit → réponse clavier corrélée →
Listen/Rhai/CallTool associate_project → Tache.project/registre →
relecture par un nouvel hôte. Aucun setter appelé par le juge ou le modèle,
champ project injecté, /project, Sairen, fournisseur ou service partagé.

## Preuves du parcours

Le client part dans une racine synthétique déclarée dans Aurora fixture et
Borealis fixture, sans --repo, sans --request préremplie ni projet fourni
au lancement. Le pilote attend l’invite puis tape une demande ambiguë.
Le gabarit AskNode propose les deux libellés, également écrits dans son texte
pour être visibles dans le client générique.

Une vraie question from=graph apparaît dans la boîte de cette tâche.
Sa proposition est dans le journal TTY AVANT que le pilote tape
«Borealis fixture». Le client transforme cette saisie en answer, reply_to
exactement égal à l’id réel de la question, by.kind=human/client=tty.
Ces champs sont attribués par l’hôte à partir du titre utilisateur de fixture,
pas passés au modèle pour qu’il les invente.

Le graphe réutilisé conserve Ask→Listen→Rhai d’identification→CallTool nommé
associate_project/on=task→Rhai du reçu. L’hôte garde la cible et l’autorité ;
la trace n’est pas un ordre d’écriture. Le modèle scripté observe seulement,
sans attribution. Deux générations scriptées et une seule question graph.

La tâche en mémoire ET le fichier taches/registre.json portent
borealis-fixture. Après fermeture du client (vrai code de sortie0), le serveur
de fixture est fermé. Un nouvel hôte appelle relire_les_taches :
project=borealis-fixture, registre octet pour octet inchangé.
Ce contrôle est une relecture hôte après association, PAS une nouvelle session
TTY --continue, une reprise de question encore pendante ou une garantie
d’arrêt physique du graphe.

La saisie est le libellé exact d’une réponse À LA QUESTION ACTIVE.
Le rouge9f0a de phrase libre non corrélée n’est donc pas requalifié comme vert,
ni une compréhension générale de «je choisis…» livrée. Les deux projets sont
des données de fixture ; pas de modèle métier projet multiproduit prétendu.

## Correctif client discriminant

La boîte TTY ignorait les questions from=graph et n’attendait que teammate.
Témoin graph_question_accepts_a_correlated_answer_without_granting_approvals :
rouge **db3047369c,0/1/0**, puis même test **f5c1ed6da0,1/0/0**.

Seul changement produit, dans tty/src/boite.rs : from=graph est reconnu pour
kind=question SEULEMENT. Approvals/proposals graph et autres origines restent
exclues ; le test vérifie ces négatifs, l’id exact de reply_to, l’absence
d’approved et la clôture de la seule attente corrélée.
Aucune ACL, route HTTP, autorité de modèle, attribution automatique ou
changement du flux partagé. Le client réemploie Action::Repondre/post_typed.

Le correctif est sous propriété TTY, recoupé avec Archi ; aucun diff concurrent
sur l’hôte ou le gabarit métier d’Archi. Le ciblé unité vert protège la frontière
d’approbation ; le vrai PTY vérifie ensuite la provenance et le transport réels.
Aucune matrice auteur/F9 ou passe générale répétée.

## Rouge de montage PTY conservé et délai déclaré

Le premier PTY890b382d91 est rouge0/1/0,6,23s : question visible mais
wait_expired à1000ms, aucune réponse enregistrée et aucun projet.
Les délais1s Ask/2s Listen/hook1000ms provenaient du témoin HTTP direct.
Le rouge reste dans receipt-pty-r1 ; il n’est pas transformé en succès.

Le SEUL gabarit de fixture TTY utilise ensuite Ask5s/Listen6s/hook5000ms,
via les mêmes options déclarées ; mémoire32GiB, jobs8 et plafond target32GiB
ne changent pas, aucun seuil livré du runtime modifié.
Le binaire TTY n’est pas rebâti pour cette adaptation de fixture.

Les horodatages du ciblé vert mesurent :
question→texte visible **1795ms**,
question→réponse humaine enregistrée **1796ms**.
Ils expliquent pourquoi la fenêtre native d’une seconde ne couvrait pas ce
parcours clavier. Ils ne constituent pas une mesure de performance exclusive
ni une preuve de cause fine du délai de rendu. Cinq secondes est un budget
de ce test automatique, pas un délai conseillé à une utilisatrice réelle.

## Composition et limites d’intégration

WorktreePC : /home/lucied/git_workspaces/tty/04-12-2026-conclusion-isolated
Depuis506f, production uniquement tty/src/boite.rs ; témoins dans
tty/src/boite_graph_question_tests.rs (+déclaration cfg test) et
projects_tests/tty_project_choice.rs (+déclaration), documents et ticket.
Graphe d’effet506f réutilisé, seules présentation et bornes de fixture adaptées.
Son nominal et négatif de substitution hôte restent dans leur propre preuve ;
pas une requalification globale de ces contrôles amont.

Target client distinct :
/home/lucied/.cache/rag3weaver-build/target-tty-project-choice-client-r2-05dec.
Target hôte de la même WT :
/home/lucied/.cache/rag3weaver-build/target-tty-conclusion-isolated-host-r1-04dec.
Deux provenances vérifiées, aucun target effacé/réaffecté. Ancien Cargo.lock
privé et targets historiques intacts. Bibliothèque2589c50f… épinglée, sous-module
codeparsers82df8c08f inchangé. Build du client corrigé0,44s, garde VERT.
SHA256 client réellement exécuté : 299a1e1a766e9e0fe51d7afd478cf575a5b1112f2b54c6e9357efaa3b5f2f72d.

Tous processus de ce contrôle fermés/nettoyés. Aucun merge, enqueue ou
déploiement ; source locale qualifiée et poussée ne signifie pas intégrée.
Le ticket multi-dépôts reste ouvert sur les autres suites et le vrai parcours
Sairen/SSH non repris. Les contrôles de conclusion d647 restent séparés.

## Preuves privées à conserver

/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-05-project-graph-client
consumer-red/green.log+rc, client-build, pty-r1/r2.log+rc, SHA du binaire,
receipt-pty-r2/proof.json (question/réponse/boîte/état/registre/journal),
reread-proof.json, sortie PTY, runs natifs zstd+JSON, qualified.json et gardes.
Manifest proof-sha256.txt SHA256 : **6abd9d11ef4f62c490b6bc7f7033fc4207b237acb6cbf9e79b78a006ed0dbdab** (3893 fichiers).
Aucun brut professionnel en Git ni copie lourde tablette.
