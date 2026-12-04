# Projection de l'origine reçue — premier rouge après composition

## Source et composition vérifiées

Nouveau worktree PC `/home/lucied/git_workspaces/ed/04-12-2026-index-card-origin`, branche `codex/ed-index-card-origin-04dec`. Source exacte exécutée **ef8d8e1ebdc0218d0ced58ec1ba4f163b6f4cd38**.

Parent hôte **081015af755722403c50ae5291f8ce839624f11e** ; ancêtres Recherche cc36b06e88 et d433b7aa9c vérifiés. Union réveil99aed absente. Témoin repris **octet pour octet** depuis9c9da952b3, avec son débit factice et ses mêmes juges/délais. Le rouge précédent et ses preuves ne sont pas réécrits.

Audit Rust : depuis0810, seuls le fichier neuf du témoin et sa déclaration de module dans worktrees.rs changent. index_origin.rs, capture/persistance/suiveur, backend et résolution canonique restent inchangés. Aucun nouveau calcul Git. Le bundle IDE est rebâti depuis les sources de cette composition, npm en mode offline ; pas de copie isolée d'app.js.

## Projection seule

UiComposant accepte le champ optionnel index_origin version1. La carte affiche target.label, target.root puis les métadonnées Git facultatives reçues. Le texte précise qu'il s'agit de Git observé au lancement, pas du commit effectivement indexé. Remote est du texte assaini fourni par l'hôte, jamais une URL de transport construite par l'IDE ; branche ou commit détaché sont rendus sans commande Git. Si l'origine manque/invalide, « identité de lancement non conservée » est explicite.

Les hooks de progression acceptent maintenant execution_id. Les cartes utilisent la clé manifeste+exécution ; les autres consommateurs existants peuvent continuer le suivi global du manifeste. Une carte sans origine ne s'approprie pas les événements d'un autre run. **Le Rag global du dépôt n'est plus utilisé comme verdict de l'exécution de cette carte.** Aucun cache de verdict persistant ni relecture backend supplémentaire n'a été ajouté. Après rechargement, l'absence d'un état corrélé reste donc un point à éprouver, pas à masquer avec l'état courant du dépôt.

## Un exact joué, puis arrêt

Sous poste/confineur32G/j8, SDK2589 épinglé, Chrome local privé, modèle scripté et embarquement synthétique sur loopback : **0/1/0, 11,29s, rc101**. Aucun fournisseur réel, appel payé, donnée Sairen, observateur réel, F9, file ou déploiement.

Le juge de racine visible **passe cette fois**. Reçu avant assertion :

```json
{
  "version": 1,
  "execution_id": "index-54ff4cf5cd15a206064756a3236aa3d3ba253a5f807972522c5ee8e4501532e9",
  "observed_at_ms": 1796415807922,
  "target": {
    "label": "code-rag3db-essai",
    "root": "/tmp/.tmpxL8g8P/rag3db-essai",
    "context": {"target": {"kind": "backend", "id": "f04438147aed"}},
    "git": {"remote": null, "branch": "essai", "commit": "0c66a5c8588d64c48818ecaf6a4f662f075a1fdd"}
  }
}
```

La carte est liée au même backend f04438147aed et le texte du DOM est :

```text
index code-rag3db-essai100 %/tmp/.tmpxL8g8P/rag3db-essaibranche observée : essai · Git observé au lancement, pas attestation du commit indexéplein texte 100 % (200/200 fichiers)
```

Le prochain juge historique, ligne147 du témoin, exige encore la sous-chaîne composite **rag3db-essai · essai** dans le texte. La projection utilise le label canonique reçu **code-rag3db-essai** et une ligne Git séparée, au lieu du champ titre hérité qui contient encore rag3db-essai · essai. C'est l'assertion « le titre de la carte » qui échoue, après l'assertion de racine. Aucune valeur Git n'est manquante dans le reçu de ce cas ; aucune raison de reconstruire le libellé depuis le basename pour satisfaire cet ancien oracle.

Le constat ne vaut pas encore acceptation de la nouvelle composition visuelle. **Pas de modification de juge après ce rouge, pas de seconde passe.** Fin de carte et réouverture ne sont pas atteintes, ni la matrice Git/absence/plusieurs exécutions. La corrélation a été raccordée en source, mais ce seul cas ne qualifie pas l'isolation entre deux exécutions concurrentes. Le contrôle natif ancien reçu annoncé par Archi sur e337318098 est une preuve séparée, pas un vert DOM transféré.

## Preuves et état final

PC exclusivement : `/home/lucied/.cache/rag3weaver-build/journaux-ed/index-card-origin-20261204-red-v1`.

- receipt-and-dom.json : reçu chat et DOM avant assertion ; observed-card.json en extrait les faits.
- Film webm **527349 octets** et sa fiche sous films/, suffixeef8d8e1ebd ; aucune copie tablette/Git.
- run.sh/source.sha/test.log/test.rc ; SDK avant/après conformes ; npm.log/bundle.log.
- composition-audit.json et rust-scope-audit.json : source hôte inchangée, témoin exact et absence de modification du runtime Rust.
- Scope **validation-yaqu9705 ROUGE101/restes[]/nettoyé**.
- Manifeste **22 fichiers / 590083 octets**, réhash0écart ; SHA256 **06593539ec14693daa438de850781c91de4be3f90283b4244150ded7e960628b**.

Le code reste poussé sur sa branche personnelle, sans dépôt en file. Première suite proposée : convenir d'un juge séparant explicitement label canonique, racine et Git observé, sans abandonner les invariants de fin/réouverture ; figer puis reprendre le même parcours seulement après autorisation. La disponibilité d'un verdict corrélé après rechargement reste une question ouverte de cette projection ; aucun repli sur le Rag courant ni correctif backend improvisé.
