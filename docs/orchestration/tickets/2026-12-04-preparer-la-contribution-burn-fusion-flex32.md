# Préparer la contribution sur les locaux F32 et Flex32 de Burn

- **État** : ouvert — PR publiée en brouillon après relecture de Lucie.
- **Famille** : produit
- **Gravité** : réponse fausse possible dans un bloc fusionné utilisant simultanément les deux types.
- **Atteignable en service** : collision prouvée dans l’allocateur de la branche principale de Burn. Le scénario OCR sur GPU n’a pas été rejoué sur cette révision.
- **Touche rag3weaver** : suivi des correctifs historiques des encodeurs et de l’OCR. Aucun changement de dépendance.
- **Pour** : orchestration pour les preuves, Lucie pour la relecture et la publication.
- **Signalé par** : Lucie, après fusion de CubeCL #1804.
- **Ouvert le** : 4 décembre 2026.

## État de la préparation

Base Burn 0ff463997af8172c23d92f2287dcf63bf492496a. Même test rouge sur la base et vert après correction. La bibliothèque burn-cubecl-fusion passe ses 57 tests, sans ignoré. Le patch s’applique à un checkout propre. Les brouillons anglais d’issue et de PR précisent en tête le rôle de Codex et les limites de validation. Les fichiers de relecture et les journaux sont conservés sur luciepc dans le dossier orchestration/04-12-2026-tracel-audit/dossier-pour-lucie. À ce stade initial, aucun envoi à tracel-ai.

Les autres sujets sont classés dans la note de revue. Les PR CubeCL #1804, CubeK #776 et Burn #6056, #6062, #6069, #6647 et #6730 sont fusionnées. Burn #6675 traite le chemin matmul et reste ouverte au relevé. La voie flash attention demeure une question de conception.

## Envoi du 4 décembre

Après relecture de leurs règles et des anciennes contributions CubeCL #1804 et CubeK #776, Lucie a confirmé sa relecture du commit ac1f04577e0ec780484e8497427ade38fa37ce37. [Issue Burn #6742](https://github.com/tracel-ai/burn/issues/6742) puis [PR #6744](https://github.com/tracel-ai/burn/pull/6744) ouvertes sous L-Defraiteur. Lien de clôture et tête de PR vérifiés. Les deux textes déclarent le rôle de Codex.

La commande officielle `cargo run-checks --backend vulkan` a passé formatage, typos, audit (une alerte autorisée), Clippy et contrôles de features. La suite s'est arrêtée sur le test de quantification Q4S dans le groupe CubeCL (206 réussis, un échec, un ignoré). Le test exact sur le main intact du même PC échoue à la même assertion avec les deux mêmes tableaux d’octets. Burn #6631 mentionnait déjà ce test. Les groupes ultérieurs n’ont pas tourné. Journaux PC dans le dossier de l’audit sous run-checks-vulkan.log et upstream-quant-vulkan.log.

## Pour reprendre

La PR est en brouillon tant que la validation complète échoue. Suivre la disposition du test de référence et les retours des mainteneurs. Aucun changement de dépendance du projet ni demande de revue à ce stade.
