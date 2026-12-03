# Modèles gardés avant ouverture et état du chat — qualification native

## Reprendre

Produit figé **f6d002128756e30eeab13d277e4453e6b6f4eda5**, branche `cx-archi-backend-model-binding-03dec-r1`, WT PC `~/git_workspaces/archi/03-12-2026-backend-model-binding-impl`, arbre propre et tête distante vérifiée. Base `b8f4d5c16cb8672fbe34cd3821476f16a188e82f` = revue sur le montage Banc `c1dec112c28bd9cb421abeeb9bd54f592421c8b0`. Rapport de preuves sur branche/WT distincts `cx-archi-backend-model-binding-proofs-03dec-r1` / `~/git_workspaces/archi/03-12-2026-backend-model-binding-proofs` ; aucun code différent du pin qualifié.

Ticket existant [connexion avant capture](../../banc/tickets/2026-12-03-le-profil-vertex-se-connecte-a-l-ouverture-avant-la-garde-capture.md). Il reste ouvert pour composition/prévol Banc et intégration. Lucie attribue l'implémentation à20:53 ; pause conservée, reprise relayée depuis l'app par orchestration. Aucun fournisseur réel lancé par Archi, ni ADC/secrets inspectés. Banc conserve seul prévol et lancement, TTY helper, Archi runtime. Aucun dépôt en file ni fusion déduit.

## Cause et raccord livré

`open_slot` transmettait PreparedBackend à l'Opener, puis `open_with_reason` connectait directement `models.llm`, hors fabriques gardées. `chat_state` appelait aussi la fabrique pour obtenir le nom/contexte. Le rouge historique Banc359d reste conservé, pas rejoué ici ; témoins hermétiques locaux ci-dessous.

- `model_source::LlmFactory` est la même signature que **ModeleNomme**, qui reste l'API du helper. L'hôte injecte sa fabrique nommée dans PreparedBackend **avant l'Opener**, à chaque ouverture/réouverture. Elle reçoit la source déclarée inchangée. Aucun nouveau hook Banc/TTY.
- `bind_llm` installe une liaison Llm ; name/context_len sont déclaratifs, le constructeur n'est appelé qu'à generate. Aucun client/scope mis en cache par cette liaison : admission réévaluée par la fabrique à chaque invocation. La façade n'ajoute ni compteur ni réserve. Le client compatible standard garde son défaut de fenêtre si aucune fenêtre n'est déclarée ; l'état IDE rend la fenêtre inconnue dans ce cas, sans sonder le client.
- `build_services` transmet le Scope courant de **cette invocation**, via la primitive B2 bind_model, pour le graphe exécuté sur un autre thread. Ce n'est pas le Scope de la première ouverture. La fabrique de campagne garde son unique MeteredLlm/Ledger ; les deux Scope du témoin gardent agent/session/run et une paire réserve/solde chacun.
- `chat_state` lit la même sélection que llm_du_chat (choix tâche, rôle large, défaut), sans entrer dans ChatModel/ModeleNomme. Modèle/contexte non déclarés restent null. `on` indique une voie configurée, **pas** des credentials/provider ou une admission capture vérifiés. Les options sans feature LLM gardent leur refus si aucune fabrique injectée. La génération llm_du_chat et les refus des profils explicites restent inchangés.
- Le constructeur Vertex/env existant est factorisé dans la frontière canonique `model_source::vertex_client_from_env` et réutilisé par connect_llm et la closure de campagne ; without_retry campagne conservé, pas d'exemption du garde statique des chemins payants. Le constructeur reste derrière l'admission. cfg de from_banc_declaration aligné sur son unique consommateur navigateur/Linux ; injection interne limitée à daemon.

Banc a relu f6d et confirmé que sa fabrique nommée couvre déjà les trois sources exactes, dont la racine. Le RAW scripté TTY n'est pas un fallback autorisé pour le vrai profil. Aucun remplacement silencieux d'identité ni effacement de models.llm. Depuis b8f4 : pas de changement UI/bundle, gabarits, locks, gitlinks ou C++.

## Témoin et rouges conservés

`daemon_host::backend_model_binding_tests` utilise une déclaration compatible loopback, un registre privé injecté, une fabrique gardée et des compteurs de fabrique/constructeur/callback. Jamais de source ADC ni endpoint externe. Il vérifie ouverture/réouverture sous vraie session et chat_state sans fabrique, refus du **vrai graphe LlmNode** avant capture avec constructeur/callback/ligne=0, puis deux générations natives sous deux Scope : constructeur2/callback2/quatre lignes, Ledger exact de l'hôte et identités distinctes. Un second témoin vérifie les métadonnées absentes sans sonder la fabrique ni inventer d'identité/fenêtre.

| Source / confinement | Résultat et diagnostic |
| --- | --- |
|707d / bi2kd1_4|Compilation refusée : profil sans navigateur laisse Campaign::from_banc_declaration inutilisé. Recette corrigée, aucun produit modifié.|
|707d / 0ky__xo8|0/1/0,0.10s : LlmNode du témoin sans response_schema. Montage corrigé423c, pas de rouge causal revendiqué.|
|423c / t8u7hy5n|Rouge causal0/1/0,1.12s : la lecture metadata entre1fois dans la fabrique au lieu de0.|
|b745 / lvj0whul|Rouge causal0/2/0,2.03s : même défaut avec ou sans métadonnées déclarées.|
|84290 / wnibz0pd|2/0/0,2.55s : premier correctif vert.|
|211d / f2vcp16x|2/0/0,2.41s : Ledger exact contrôlé aussi dans la fabrique ; aucune nouvelle faute de registre trouvée, pas de correctif opportuniste. Le nom de journal ledger-red n'en change pas le verdict vert.|
|211d / 2t29mqnp|58/1/0,61.81s : garde statique signale le constructeur Vertex dupliqué dans campagne ; centralisé dans model_source, aucun allow/exemption.|
|e288 / j87pmuna|58/1/0,64.44s : nouveau montage de réouverture appelle close sans session ; corrigé avec vraie session, garde conservée.|
|**f6d / 2vlsghb3**|**59/0/0,45.91s + F9 exact9/9**, arbre propre. VERT0/restes[]/nettoyétrue.|

Les59 juges natifs comprennent2nouveaux et les régressions campagnes, budget quotidien, helper capture/profil, ouverture backend et Ledger. Pas59nouveaux juges, ni lib entière, navigateur/film de concession, provider ou capacité de persistance d'enfant qualifiés ici. Tous les confinements du tableau sont nettoyés/restes[], les rouges restent rouges.

## Commande et preuves PC

Depuis le WT produit figé :

```bash
R="$HOME/.cache/rag3weaver-build"
POSTE_MEM_MAX=32G "$R/poste" cpu timeout 1800 \
  python3 extension/rag3weaver/scripts/confiner_validation.py lancer --delai 1750 -- \
  bash "$R/archi-model-binding-qualification.sh"
```

La recette affirme le SHA complet, appelle cargo_magasin test --lib avec `rag3db-native,code,daemon,openai-llm,token-count,navigateur`, -j8, filtres natifs ciblés, --nocapture --test-threads=1, puis check_features.sh9jeux. `navigateur` est compilé pour respecter le profil Banc ; aucun test navigateur/payant sélectionné. SDK épinglé `rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`. Target Archi unique `~/.cache/rag3weaver-build/archi-witness-close-02dec-target`, reprise par garde commune. Pas de service partagé modifié.

Preuves immuables PC `~/.cache/rag3weaver-build/archi-backend-model-binding-proofs-v1` : **64 fichiers/1591479 octets**, manifest SHA256 **be694531eef64eef69e966894e894464c2ceaae6986b2786e793007be1f3a5d4** ; réhash intégral zéro écart. Recettes/logs, neuf autorités/recettes/enfants/verdicts, logs F9, inventaire et patch/source figée. Aucune copie vers tablette.

## Transmission et limites

Pin produit complet transmis à Banc et TTY après59verts+F9 ; Banc peut composer ce pin et doit qualifier son prévol exact avant son lancement. Cette livraison ne prouve ni disponibilité Vertex, ni validité des credentials, ni solde réel admissible, ni résultat métier concession ; les gardes de Banc restent obligatoires. L'intégration et les parents historiques du montage sont une étape distincte : aucun dépôt/master annoncé par Archi. Le ticket reste ouvert.
