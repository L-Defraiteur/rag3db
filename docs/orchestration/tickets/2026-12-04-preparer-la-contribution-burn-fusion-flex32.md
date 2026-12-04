# Préparer la contribution sur les locaux F32 et Flex32 de Burn

- **État** : ouvert — brouillons préparés et testés, publication réservée à Lucie.
- **Famille** : produit
- **Gravité** : réponse fausse possible dans un bloc fusionné utilisant simultanément les deux types.
- **Atteignable en service** : collision prouvée dans l’allocateur de la branche principale de Burn. Le scénario OCR sur GPU n’a pas été rejoué sur cette révision.
- **Touche rag3weaver** : suivi des correctifs historiques des encodeurs et de l’OCR. Aucun changement de dépendance.
- **Pour** : orchestration pour les preuves, Lucie pour la relecture et la publication.
- **Signalé par** : Lucie, après fusion de CubeCL #1804.
- **Ouvert le** : 4 décembre 2026.

## État de la préparation

Base Burn 0ff463997af8172c23d92f2287dcf63bf492496a. Même test rouge sur la base et vert après correction. La bibliothèque burn-cubecl-fusion passe ses 57 tests, sans ignoré. Le patch s’applique à un checkout propre. Les brouillons anglais d’issue et de PR précisent en tête le rôle de Codex et les limites de validation. Les fichiers de relecture et les journaux sont conservés sur luciepc dans le dossier orchestration/04-12-2026-tracel-audit/dossier-pour-lucie. Aucun message, issue ou PR adressé à tracel-ai.

Les autres sujets sont classés dans la note de revue. Les PR CubeCL #1804, CubeK #776 et Burn #6056, #6062, #6069, #6647 et #6730 sont fusionnées. Burn #6675 traite le chemin matmul et reste ouverte au relevé. La voie flash attention demeure une question de conception.

## Pour reprendre

Relire le diff et les deux descriptions. Vérifier la tête amont et les discussions juste avant tout envoi. Si Lucie souhaite soumettre le correctif, commencer par l’issue proposée, ajouter le lien à la PR et compléter honnêtement les cases de revue et de validation. Conserver la mention d’assistance IA dans les deux textes.
