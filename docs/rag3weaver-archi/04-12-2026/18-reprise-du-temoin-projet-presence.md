# Reprise du témoin projet / présence — 4 décembre 2026

## Réalisé et verdict

Témoin original 7b1f3f5992eb47ea8227a4ddd98285e195f12cf8 conservé. Après alimentation du cache par orchestration, la reprise-1 construit le TTY mais refuse la compilation native : E0753 (commentaire interne dans include!) et deux E0277 (ToolDef non Serialize ; String + &String). Le premier refus offline antérieur reste intact. Validation reprise-1 : validation-_txe_g0u, ROUGE.

Sur autorisation explicite, source 00f4a33fae : seul changement //! vers // en première ligne du témoin. Diff vérifié : aucune assertion ni instruction changée, aucun produit changé. Branche distante vérifiée avant lancement.

Une seule reprise du même filtre exact, sous poste cpu / 32G / j8 / confineur, nouveaux journaux reprise-2. E0753 absent ; compilation refusée par les deux E0277 déjà visibles dans reprise-1, lignes 46 et 110. Validation validation-2x8dqzj5 ROUGE. Aucun test exécuté, aucune session TTY ni hôte de fixture lancé, aucun appel modèle. Le premier invariant projet/présence reste NON ATTEINT : le harnais ne compile pas. Ce refus ne prouve aucun défaut de sélection de projet ou de livraison.

## Reprendre

PC exclusivement. WT : /home/lucied/git_workspaces/archi/04-12-2026-project-presence-reprise ; branche codex/archi-project-presence-reprise-04dec. Source du dernier essai : 00f4a33fae. Arrêt après le rouge, aucune autre correction ni relance.

Prochaine action utile : correction bornée du harnais pour observer les propriétés sérialisables des ToolDef et concaténer les chaînes via &str, sans modifier les assertions ; non effectuée dans cette passe.

Preuves privées à conserver : /home/lucied/.cache/rag3weaver-build/archi-project-presence-20261204/reprise-1 et reprise-2. Le manifeste reprise-2 vaut SHA256 064b001aefc86ea8e0b6566eb353d099fe79c7b150c3c55176d2571aa78eb5ee. TTY construit : SHA256 2feb26f5d4d28e0d4f667af9c7fba1cc29bb71bdc0c51b2b0156d49aedca271d. Aucun accès Sairen, fournisseur, file, déploiement ou API nouvelle. Aucun invariant de pairs/adresse/livraison atteint.
