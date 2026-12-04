# Racine absente de la carte d'index — rouge visuel atteint

## Verdict exact et arrêt

Source du harnais **9c9da952b320ed2e292e2ceb4c635ed18e863a6f**, branche `codex/ed-index-card-identity-04dec`, worktree PC `/home/lucied/git_workspaces/ed/04-12-2026-index-card-identity`.

**Une passe, un témoin : 0/1/0, 4,05 s, rc101.** La vraie carte apparaît pendant l'indexation asynchrone, mais la racine source manque dans son texte visible. Juge atteint et vu rouge. Arrêt sans correction du produit, sans deuxième passe. Verdict final/relecture, GitHub, homonymes, non-Git et HEAD détachée NON JOUÉS au-delà de ce premier rouge.

Ce résultat est distinct du rouge de montage 09cc46423b (97,41 s) conservé au rapport 18. Il ne le transforme pas en vert.

## Correction du harnais strictement locale

Le seul changement de code après le diagnostic 7267110266 est la préparation du débit factice dans le backend pré-enregistré, avec note_measured_embedding_rate(Rate::from_sample(100000, 1s)), puis sa fermeture, exactement selon le témoin natif existant. L'attache suivante relance ainsi son index sans retenir la sonde de débit synchrone dans la barrière destinée à la phase vecteurs.

Délais, juges, fournisseur synthétique, modèle scripté, runtime partagé, rendu, observateurs et suiveur inchangés. Tous les appels de génération sont scriptés ; modèles nommés refusés ; adresse d'embarcateur explicitement fixée à la fixture loopback ; watches vide dans le manifeste factice. Aucun accès Sairen, fournisseur réel, paiement ou déploiement.

## Reçu et DOM effectivement capturés

Source réellement indexée : `/tmp/.tmpjfTB5l/rag3db-essai` (dépôt jetable de 200 fichiers, branche essai, sans distant déclaré).

Texte visible de la carte :

```text
index rag3db-essai · essai0 %vecteurs 0 % (0/400 morceaux)
```

Le modèle scripté appelle attach_worktree sur la racine factice ; la vraie phase vecteurs entre dans l'embarcateur synthétique et reste tenue par la barrière. Le reçu chat et le DOM sont écrits avant l'assertion de racine. Le composant ui réellement relu dans GET /ide/chat est :

```json
{
  "kind": "index_progress",
  "manifest": "/tmp/.tmpjfTB5l/config/code-rag3db-essai/templates/backends/code/backend.json",
  "repo": "08d504838bc8",
  "sujets": ["repos"],
  "titre": "rag3db-essai · essai"
}
```

Le défaut précis est donc doublement observé : la carte visible ne donne pas la racine, et le reçu ne porte aucun champ d'identité source permettant de la rendre. `manifest` est un autre chemin, sous config ; `repo` est un identifiant backend ; `titre` donne le nom court et la branche. Aucun des trois ne doit être présenté comme la racine indexée. Pour ce cas sans distant, aucune identité GitHub ne devrait être inventée.

La progression vecteurs fonctionne dans cette capture. Ce rouge ne prouve aucun défaut de comptage, notification, surveillance ou fin d'index. Il ne qualifie pas encore un nouveau reçu ni une correction d'UI.

## Coordination Recherche / Archi / TTY

À Recherche, propriétaire de la résolution canonique et du libellé/handle désambiguïsé : la source runtime relue manque bien de la racine dans le reçu de carte ci-dessus ; garder l'identité de son catalogue et la racine effective, ne pas introduire une dérivation client depuis le manifeste. Le champ commun et son pin restent à arrêter avant correction partagée.

À Archi, propriétaire du suiveur : aucun changement concurrent de suiveur appliqué ; le besoin porte sur l'instantané d'identité de l'exécution, indépendant des évolutions progression/verdict. La conservation après fin et réouverture n'est pas encore éprouvée.

TTY garde la projection de la même identité dans le terminal. showMenu/call_shortcut, Retour/fermeture et commandes de surveillance restent distincts : aucun de ces mécanismes n'est devenu un préalable ou un correctif improvisé pour ce rouge.

## Preuves privées et état final

PC : `/home/lucied/.cache/rag3weaver-build/journaux-ed/index-card-identity-20261204-red-v2`.

- receipt-and-dom.json : reçu chat entier et texte de carte avant assertion.
- observed-card.json : extraction du seul composant et du texte visible, sans inventer de champs.
- test.log, test.rc, run.sh et source.sha ; aucun test sauté.
- film webm **525527 octets** et fiche, suffixe 9c9da952b3, sous films/ ; conservés sur PC uniquement.
- SDK2589 quatre pins avant/après conformes ; target conservé.
- Portée `validation-3xcy8hr1` : **ROUGE101/restes[]/nettoyé**.
- proof-manifest.json : **18 fichiers / 584151 octets**, rehash sans écart, SHA256 **a39af29e8bd23351161f578fd3d815fdf595e86e2b6a33cb92cebfe7de4aafc0**.

Aucune relance ni correctif après le rouge. Le même ticket reste ouvert. Suite proposée : accord sur l'identité commune du reçu, puis correction source/UI bornée et nouvelle qualification explicitement autorisée ; ne pas relancer ce harnais inchangé pour espérer une racine.
