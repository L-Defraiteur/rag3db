# Cibles attachées : témoin minimal avant diagnostic produit

Ticket existant orchestration2026-12-04-rechercher-un-depot-attache-depuis-le-parent.md,
contrat800c948947 et précisionda4022b65f. Copie du ticket exact portée dans ce lot,
branche orchestration INCHANGÉE. Base masterd5beef3300d43ff3155ad9dcd2a75409dd3e7bda.

## Portée de cette première exécution

Un seul témoin de lib, vrais hôte/tâche et deux dépôts git TempDir homonymes,
chacun son marqueur. Parent atelier non indexé et vide ; fixtures hors de son
workspace donc absentes de la copie de tâche. Faux CallbackLlm uniquement,
pas de fournisseur, service partagé, fichiers utilisateur ou déploiement.
Capture du catalogue effectivement offert et de chaque reçu rendu au modèle.
Le modèle lit context.target dans list_worktrees, cherche en mode indexed,
ouvre src/lib.rs lignes3..5 de la cible reçue, puis demande une cible inexistante.
Les juges contrôlent identité effective, absence du marqueurB et refus étranger.
Aucun correctif runtime/outil/gabarit avant le résultat ; seulement fichier test
et déclaration cfg(test). Arrêt au premier rouge, aucune relance automatique.
Le test ne prétend PAS qualifier les handles détenus/révocation/reprise de tâche.

## Composition déjà lue

- HostedInvocations résout target.kind=backend/id exact, refuse vide/inconnu/
  ambigu/auto-invocation, transmet view, politique lecture et domaine identique,
  et rend metadata.invocation.target (backend effectif). Ce n'est pas un handle
  persistant détenu par une tâche, ni un catalogue d'autorisations par tâche.
- Atelier search_code expose context requis ; list_worktrees renvoie le contexte
  dans sa réponse textuelle. Ce listing peut reprendre un index arrêté : ce
  n'est PAS la découverte pure de métadonnées promise par le nouveau contrat.
- Vues tâches/session : vue active et ensemble admis contrôlés ; elles désignent
  la couche/worktree de lecture, distincte de l'identité backend. Ne pas traiter
  un idbackend comme un nom de vue ni créer un registre avant diagnostic.

## Recette minimale figée avant exécution

PC seulement, target-recherche unique via garde commune réelle (reprise du
propriétaire ancien si nécessaire), poste cpu32G/j8, SDK2589c50f du magasin,
pas de rebâti C++, profil sans features par défaut puis code/daemon/native/
token-count, un exact, timeout900s. Chaque index fixture attend au plus120s.
Source/test publiés AVANT essai, log neuf avec SHA et état propre. Si compilation,
fixture ou juge rougit : conserver la première cause et STOP, pas de fix/rejeu.

## Suites du contrat, NON écrites/NON jouées ici

Après ce premier témoin : acquisition automatique dans le reçu d'indexation,
inventaire de handles par tâche, idempotence et réouverture, homonymes/vues,
droits à acquisition ET usage après révocation. PrécisionLucie : une cible
VISIBLE au catalogue reste découvrable même SANS droit de l'ouvrir ; proposer
son ouverture à l'utilisatrice, sans acquisition ni recherche de contenu avant
accord effectif. Cible non découvrable absente du catalogue. Ce cas autorisation
figure dans la recette future, pas un blocage ajouté avant le témoin de routage.

## Complément Git du contrat, ff14c5d11c

Dès la découverte et l'inventaire : pour une cible Git, identité distante
PUBLIABLE, branche ou HEAD détachée, commit connu et si utile worktree.
Sans distant/hors Git sont valides. Lire seulement les métadonnées visibles
au catalogue, sans ouvrir la cible et sans URL de transport brute. Cette
précision complète la recette future, sans changer l'unique témoin de routage
prépublié f34b1d51717c462308d7a1081ceb4d091c057267. Les deux fixtures de ce
témoin sont Git sans distant ; leurs identités backend ne sont jamais déduites
de leur nom commun. Métadonnées complètes/accord/handles NON qualifiés ici.
