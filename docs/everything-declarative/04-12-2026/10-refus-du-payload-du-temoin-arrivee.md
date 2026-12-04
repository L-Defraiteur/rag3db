# Même témoin : compilation corrigée, payload refusé

Même [ticket](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md).
Source **08b4f13b9adf1d00576aebd61eba1a1ae38a257a** publiée avant passe : seul
snapshot ToolDef corrigé par ses champs explicites, ancien refus compile ae73
et diagnostic d68b conservés. Aucun derive ni runtime modifié.

Même exact : compilation réussie puis **0/1/0**, rc101,0.11s.
Premier refus exécuté : `actual request reception: octets base64 de pièce absents`.
La capture `trace/reception-before-assert.json` conserve la réponse avant assertion.
Cause vérifiée dans incoming et l'oracle3aa : le harnais envoie **data**, le contrat
existant exige **data_base64**. Défaut du payload du harnais, pas défaut produit
réception/sonde/indice ; aucun reçu, octet reçu, probe ou tour modèle atteint.

Correction ciblée identifiée mais NON APPLIQUÉE : remplacer la clé du payload du
témoin par data_base64, en gardant nom/MIME/octet/texte/juge inchangés. Aucun fallback
ou deuxième schéma de réception à ajouter. Arrêt respecté, pas de relance. Texte,
révocation et avis absent restent non joués ; aucun rouge d'absence d'indice acquis.
Scope **ROUGE101/restes[]/nettoyé**. [Reçus](arrival-hint-reception-refusal-manifest.json) :
16fichiers, SHA256`5d4c8940acafdf1f03a92b2a7532ad8fd79e05121c070971e8e39b4fcf4724bc`, sous `/home/lucied/.cache/rag3weaver-build/journaux-ed/arrival-hint-context-20261204-red-v2` sur PC.
