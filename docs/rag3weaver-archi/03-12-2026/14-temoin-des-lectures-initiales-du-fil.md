# Lectures initiales du fil : témoin causal et correctif borné

## Reprendre

Sur **luciepc uniquement**, WT `~/git_workspaces/archi/03-12-2026-task-thread-bootstrap`, branche `cx-archi-task-thread-bootstrap-03dec-r1`. Base exacte Banc `80f119652b37fae5f5595f7d5c4ef33550f92514`, produit qualifié **5d67a7fc4da07a6e299694324d710e767b67821d**. Le pin c793 était un diagnostic documentaire, pas cette composition runtime. ED a confirmé les fichiers libres ; Banc garde concession et Navigateur. Aucun dépôt, fusion ou rejeu métier dans ce lot.

Ticket porteur : [fil ouvert tôt](../../banc/tickets/2026-12-03-le-fil-ouvert-tot-ne-montre-pas-la-lecture-deleguee.md), conservé ouvert. La première réponse a125 n'existe pas dans les preuves historiques : **pas d'attribution rétrospective**. `teammate_files` exige déjà une tâche enregistrée ; le témoin ne fabrique pas un backend nul.

## Témoin et cause

Le module séparé `daemon_host/task_thread_bootstrap_tests.rs` réutilise la fixture live existante. CDP retient deux réponses HTTP **réelles**, corps JSON conservés `ok:true/items:[]`, avant publication de la demande. Le vrai enfant exécute `read_file notes/deliveries.csv` ; sa deuxième réponse reste retenue. L'API et le DOM montrent acteur, chemin, run et call identiques. Le juge livre ensuite les anciennes réponses sans reload : elles effacent la lecture avant retour enfant sur bce7. La réponse la plus tardive remplaçait l'état sans vérifier son rang de lecture.

Sur 5d67, l'époque du fil invalide les réponses supplantées, après réseau et après JSON, ainsi que leurs erreurs. Changer page/verbosité révoque les lectures ; l'abonnement de flux nettoie ses anciens timers/callbacks et prend les dépendances backend/verbosité. Aucun polling ajouté. Ancre, ACK, host.ts, Nav et backend runtime restent inchangés. Bundle canonique rebâti depuis les sources composées, worker et CSS préservés.

## Rouges conservés et qualification

- 369f5c1b54 : 0/1/0, 22.69 s, `validation-09oj942o`. Harnais réarmé au remontage ; corrigé par armement unique sessionStorage, avant tout correctif produit.
- **bce7b5048a** : rouge produit **0/1/0, 2.80 s**, `validation-bnjnp64w`. Deux lectures initiales vides ; une action visible avant livraison, zéro après ; pas de step_done avant libération ; remontage retrouve une action réelle.
- **5d67** sans token-count : **4/0/0, 7.22 s**, `validation-t3tocjrf`. Nouveau témoin + live + budget enfant nul + capacité sans événements.
- Contrôles supplémentaires sans token-count : 0/7/0, 5.62 s, `validation-lnykawid`. Tous refusés à l'ingestion de la fixture atelier avant assertions navigateur : compteur granite requis. Erreur de recette diagnostiquée dans `archi-bootstrap-controls-diagnostic.txt`, aucun assouplissement produit.
- **5d67** profil explicite avec token-count : **11/0/0, 54.11 s**, `validation-kcfbze44` VERT/nettoyé. Nouveau témoin + trois live + trois ancre + trois ACK + boîte tardive. Aucune exclusion ni ignoré. Ce n'est pas F9, la lib entière ou le parcours métier board.

Commande exécutée sur le pin produit figé, depuis le WT indiqué :

```bash
R="$HOME/.cache/rag3weaver-build"
POSTE_MEM_MAX=32G "$R/poste" cpu timeout 1200 \
  python3 extension/rag3weaver/scripts/confiner_validation.py lancer --delai 1100 -- \
  bash "$R/archi-bootstrap-token-controls.sh"
```

La recette conservée appelle `cargo_magasin.sh test --lib --features rag3db-native,code,daemon,openai-llm,navigateur,token-count -j8`, avec les cinq filtres `task_thread_bootstrap_tests`, `delegation_live_tests`, `ide_card_tests::answer_ack`, `ide_card_tests::late_mailbox_reply`, `hive_anchor_tests`, `--nocapture --test-threads=1`. SDK épinglé `rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`, target Archi unique `~/.cache/rag3weaver-build/archi-witness-close-02dec-target` repris par garde commune. Pas de modèle réel ni service partagé.

## Preuves et suite

PC `~/.cache/rag3weaver-build/archi-task-thread-initial-proofs-v1` : **40 fichiers/636035 octets**, manifest SHA256 **3a638e3eb9e7735c1a0458def6fa15f2458e972f4d70664a48e93fdd9b62001d**, réhash intégral zéro écart. Journaux, recettes, corps initiaux, DOM/API/événements, refus et verdicts confinés conservés. Aucune copie vers tablette.

Banc reçoit le pin produit et cette borne pour composer/reprendre son montage quand disponible, sans doublon ici. Le ticket reste ouvert pour la vérification métier et l'intégration ; le mécanisme historique d'a125 demeure non attribué sans sa réponse initiale. Les dépendances de dépôt ancre/carte/live ne sont ni levées ni déposées par ce témoin.
