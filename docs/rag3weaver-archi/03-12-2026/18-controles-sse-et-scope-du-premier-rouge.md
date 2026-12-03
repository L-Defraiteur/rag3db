# Contrôles SSE et Scope du premier rouge concession

## Reprendre

Sur luciepc uniquement. Source figée **90de893bdfd6385cde67f51b92d92e5c9607504a**, branche `cx-archi-concession-stream-controls-03dec-r1`, WT `~/git_workspaces/archi/03-12-2026-concession-stream-controls`, base documentaire2f9 sur le produit observé699c. Preuves sur branche/WT distincts `cx-archi-concession-stream-controls-proofs-03dec-r1` / `~/git_workspaces/archi/03-12-2026-concession-stream-controls-proofs`. Le code est identique à la tête qualifiée ; aucun correctif de logique runtime dans ce lot.

Ticket existant [juge concession réelle](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md), diagnostic [rapport17](17-premier-rouge-concession-sortie-json-et-delai.md). Banc conserve film, trace, verdict et coût originaux. Aucun fournisseur, rejeu concession, seuil/reset, mouvement de file ou copie vers tablette.

## Voie réelle d'assemblage et validation

Le module `openai_llm/concession_stream_controls.rs` appelle le **vrai read_sse**, à partir de trames synthétiques. Un caractère Unicode par delta fragmente les échappements JSON ; un BufReader de capacité1 fragmente aussi les octets UTF-8 du transport. Le même ID change d'index comme dans les cas Vertex, puis les deltas anonymes suivent cet index. On compare exactement les octets du Finish à ceux fournis. Ce n'est pas une reconstruction des trames historiques manquantes.

Les appels assemblés passent ensuite par **BackendTools**, un **DaemonHost privé avec vraie session** et le vrai graphe livré `atelier_write.mmd`/EcrireFichierNode. Les fichiers créés sont du texte de test, jamais exécuté. Pas de second validateur qui imiterait la voie réelle.

| Cas contrôlé | Résultat observé |
| --- | --- |
| Arguments complets, fin tool_calls | Finish ToolCall, JSON valide, fichier écrit avec les octets attendus, accents et échappements conservés. |
| Arguments incomplets historiques, fin length | Finish MaxTokens, arguments exacts6927octets/SHA7fb0eff46e1ef0d5c1057f9eec5605e4f2c2d6b5adc13133a3b80c8751feadc9, refus EOFligne1col6927 ; aucun fichier ou dossier créé dans le workspace. |
| Arguments **complets**, fin length | Finish MaxTokens **et** JSON valide : l'appel reste accepté par la validation et écrit le fichier complet. La raison length seule ne suffit donc pas à déclarer tous les appels invalides. |

Le cas négatif conserve son erreur : son témoin vert constate le refus attendu, il ne transforme pas cette écriture tronquée en écriture réussie. La chaîne synthétique ne perd ni ne réécrit les arguments dans ces cas. L'assemblage de l'échange réel reste non vérifiable intégralement, faute de deltas réseau conservés ; aucune correction spéculative du concaténateur n'est livrée.

## Scope : refus d'admission et absence d'annulation automatique

Le module `usage_ledger/delegation/concession_scope_controls.rs` utilise les primitives existantes root_at/check_at/reserve/bind_model/MeteredLlm, un Ledger privé et des CallbackLlm locaux. La politique de test garde timeout120s, sans modifier la politique produit ; certains roots sont créés avec une origine temporelle antérieure pour contrôler leur âge.

- Root déjà expiré : deux tentatives generate refusées avant Callback, zéro réserve/ligne ; la copie du Scope garde exactement son échéance.
- Frontière déterministe : root et enfant/copies acceptent à119s, refusent à120s et200s ; l'enfant créé à10s ne repousse pas l'échéance racine.
- Appel admis et retenu : root de120s, origine de test119s auparavant. Le Callback est effectivement entré et retenu ; on attend l'expiration réelle de la seconde restante. Scope.check refuse alors, mais le Callback reste bloqué jusqu'à sa **libération explicite par le témoin**. Il finit avec succès après expiration, sa réservation est soldée une seule fois (deux lignes). La nouvelle génération est refusée : compteur Callback reste1, aucune nouvelle réserve.

Cela observe une admission respectée et l'absence d'arrêt automatique du Callback par cette couche Scope. Ce n'est pas une preuve d'annulation d'un SDK distant, d'une socket, d'un GPU ou de toute opération en vol. La validation write contrôlée séparément porte le JSON et les permissions, pas une nouvelle garde temporelle globale des effets de l'Agent. Aucune garantie d'annulation physique ni de refus de toute mutation tardive n'est ajoutée par ces tests.

## Premier rouge conservé et qualification

- **3afa385e67** : **4/1/0,1.32s**, `validation-6gv0_rs8` ROUGE/nettoyé/restes[]. Le flux complet est assemblé mais le montage ouvre un Backend nu : le vrai nœud refuse « ce dépôt n'est pas ouvert par un hôte ». Les trois Scope et le refus EOF passent déjà. Correction de **montage**, par vrai hôte/session et fermeture RAII ; aucune garde/parser/assembleur changé.
- **0b7dd6776a** : **5/0/0,2.70s**, `validation-0grsjpcv` VERT/nettoyé/restes[].
- **90de893bdf** : **35/0/0,3.60s**, puis **F9 exact9/9**, arbre propre. `validation-1iu354k_` VERT0/nettoyé/restes[]. Six nouveaux juges, vingt-neuf régressions assemblage et B2 ; pas35nouveaux juges ni lib entière, démo métier ou provider qualifiés.

Le rouge historique699c et son verdict métier NONQUALIFIÉ demeurent ceux de Banc. Ce lot ne livre ni correction de normalisation métier, ni relance réelle, ni classification enrichie de sortie tronquée, ni arrêt terminal de boucle controller après expiration ; ces suites restent distinctes au ticket. Les contrôles bornent ces changements futurs, notamment en gardant le cas JSON complet+length valide.

## Commande et preuves

Depuis le WT source figé :

```bash
R="$HOME/.cache/rag3weaver-build"
POSTE_MEM_MAX=32G "$R/poste" cpu timeout 1800 \
  python3 extension/rag3weaver/scripts/confiner_validation.py lancer --delai 1750 -- \
  bash "$R/archi-concession-stream-controls-qualification.sh"
```

La recette affirme le SHA complet, lance cargo_magasin test --lib avec `rag3db-native,code,daemon,openai-llm,token-count,navigateur`, -j8, filtres des nouveaux modules + cinq régressions SSE + suites B2, --nocapture --test-threads=1 ; puis check_features.sh9jeux. `navigateur` est compilé pour la cohérence du montage Banc, aucun test navigateur/payant sélectionné. SDK épinglé `rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`, target Archi unique `~/.cache/rag3weaver-build/archi-witness-close-02dec-target` repris par garde commune.

Preuves PC `~/.cache/rag3weaver-build/archi-concession-stream-controls-proofs-v1` : **31 fichiers/469412 octets**, manifest SHA256 **d83fd6130176c4b93dac380192f14e191c9d6422c6b13b5b4c459e7f7cba7eae**, réhash intégral zéro écart. Journaux/recettes, trois confinements/verdicts, logs F9, résultats synthétiques structurés controls.json, source/patch test-only conservés. Les raccords des fichiers de production sont uniquement des déclarations de modules cfg(test) ; tous les corps de logique runtime sont préservés.
