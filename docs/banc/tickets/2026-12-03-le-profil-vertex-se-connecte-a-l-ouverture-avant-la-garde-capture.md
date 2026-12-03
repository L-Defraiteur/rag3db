# Le profil Vertex se connecte à l'ouverture avant la garde de capture

- **État** : ouvert — rouge natif359d311056, avant tout appel payé concession
- **Famille** : produit
- **Gravité** : bloque le lancement gardé sans autoriser une connexion brute hors campagne
- **Atteignable en service** : oui, ouverture d'un backend avec models.llm
- **Touche rag3weaver** : oui, frontière services du backend / fabriques hôte
- **Pour** : Archi (frontière runtime), TTY (helper/profile) ; Banc garde l'essai réel
- **Signalé par** : Banc, prévol réel concession PC du3décembre18:43

Parent : [juge et raccord concession](2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md).
Capture : [ticket concession](2026-12-03-filmer-la-concession-dans-le-fil-ide.md).

## Rouge précis et source

Branche banc/03-12-2026-concession-ide, source359d311056 ; module neuf
src/daemon_host/concession_vertex_tests.rs, témoin
real_profile_refuses_before_capture_without_constructing_the_provider.
Compile réussie,1test joué/0PASS/1FAIL/0ignored,0.16s,Cargo101.
Preuve PC : ~/.cache/rag3weaver-build/banc-concession-vertex-preflight-20261203-1843/run.log.

prepare_complete_with_profile écrit les trois ModelSource réelles AVANT copie,
résolution et wrappers (contrat TTY3bdbd11ad6 conservé). Après configure_host,
concession_two_agents.rs:369 appelle host.with_backend(&h,...). Backend::open
joint models.llm par connect_llm dans backend.rs, avant l'exécution des fabriques
chat/named gardées du montage. Erreur exacte : models.llm
(deepseek-ai/deepseek-v4.1-flash-maas), jeton Vertex, aucun identifiant Google.
Le refus prouve le chemin de connexion brut, pas un défaut d'identifiants à
corriger en fournissant le JSON au prévol. Ne pas lancer le payé sur ce chemin.

Les closures campagne paresseuses ont été explicitement substituées aux raws
scriptés, partagé le même Arc Ledger et reçu CaptureGate ; cela ne couvre pas
ce second chemin dans les services du backend. Ni Callback renommé, ni repli
sur un modèle local admis. Aucun nouveau fournisseur payant appelé ; aucune
inspection/copie/affichage du JSON. Marqueur première tentative absent.

## Frontière attendue et preuve de fin

Coordonner une seule solution à la source propriétaire : déclaration et identité
réelles conservées, services LLM du backend et fabriques hôte passant par la
même autorité de capture/campagne/Scope, sans seconde réservation ni ledger
implicite. Éviter d'effacer temporairement models.llm après la résolution pour
cacher le chemin. Un simple réglage d'ADC ne répond pas au défaut de frontière.

Rejouer ce témoin refusant toute construction SDK avant capture, et les
contrôles des rôles/absence de repli ; conserver le rouge. Puis montage exact
film prêt, connexion admise après gardes, facturation identités réelle. Aucun
appel payé de smoke test. La recherche naturelle du résultat que le modèle doit
construire reste un résultat à mesurer, pas un préalable de ce correctif.

## Reprise depuis l'app après levée de pause Lucie

Commande PC de reprise exécutée : worktree concession c1dec112c2 propre,
quatre anciennes unités Banc inactives, marqueur concession-first-attempt absent.
Preuve privée PC :
`~/.cache/rag3weaver-build/banc-concession-reprise-app-20261203/reprise.json`.
La branche Archi707d33366c apporte le témoin, aucun correctif produit encore.
Archi confirme reprise de la qualification après refus compilation de recette
sans navigateur ; aucun rouge causal ni API/pin correctif qualifié annoncé.
Archi runtime/TTY helper sollicités ; Banc seul garde composition et lancement.
Aucun rejeu de l'ancien chemin bloqué, aucun appel modèle ni accès identifiants.
Dès pin compatible qualifié : composition, prévol entier et tentative filmée
sans nouveau GO humain si vert, dans la marge mensuelle et les caps existants.
La recherche naturelle reste un résultat à mesurer, pas un préalable de réussite.
L'ancien inventaire G UNKNOWN reste historique ; décision directe Lucie et
registre commun PC gouvernent cette campagne, aucun nouvel audit global requis.

## Revue Archi de la frontière

[Rapport Archi 15](../../rag3weaver-archi/03-12-2026/15-liaison-des-modeles-avant-ouverture.md) : chemin brut open_slot→opener→open_with_reason→connect_llm confirmé sur359d ; seconde porte chat_state→llm_du_chat confirmée. Proposition de liaison modèle/source avant ouverture et façade aux métadonnées sans constructeur, fabriques gardées communes et Scope à l'invocation, compteur unique. API/prototype/témoins supplémentaires NON implémentés/NON joués. Archi garde runtime, TTY helper, Banc lancement ; pas d'ADC ni override tardif du service admis comme correction.

## Implémentation attribuée par Lucie à 20:53

WT neuf PC `~/git_workspaces/archi/03-12-2026-backend-model-binding-impl`, branche `cx-archi-backend-model-binding-03dec-r1`, base b8f4. Témoin natif hermétique publié avant correction : source compatible strictement loopback, fabrique gardée/constructeur/callback comptés, registre privé injecté (aucun registre utilisateur), ouverture + vrai chat_state sans construction, vrai graphe LlmNode refusé avant capture, puis deux identités Scope distinctes et une seule paire réserve/solde par génération. Aucun provider réel/ADC ni prévol Banc lancé par Archi.

707d conservé : `validation-bi2kd1_4` refuse compilation car profil sans navigateur laisse Campaign::from_banc_declaration inutilisé ; recette corrigée avec navigateur, filtre natif seul. `validation-0ky__xo8` joue 0/1/0 en0.10s et refuse la déclaration LlmNode sans response_schema : correction de montage par schéma JSON objet, aucun changement produit. Rouge causal toujours attendu après ces deux diagnostics.

Rouge causal `423c8d273b` : 0/1/0 1.12s, `validation-t8u7hy5n`, assertion de métadonnées constructeur/fabrique=1 au lieu de0. Témoin complémentaire publié avant correction : sans métadonnées déclarées, chat_state ne doit pas sonder sa fabrique ni inventer modèle/contexte.

84290e77fa passe 2/0/0 en2.55s, `validation-wnibz0pd` VERT/nettoyé : ouverture/métadonnées sans fabrique, graphe fermé sans constructeur, deux Scope et quatre lignes privées. Contrôle renforcé publié séparément avant suite : la fabrique doit aussi retrouver l'Arc Ledger de l'hôte sur le thread du graphe, pas seulement garder le registre explicite de notre double.

Contrôle Ledger renforcé211d0e7940 : 2/0/0 2.41s, `validation-f2vcp16x` VERT. L'Arc hôte est déjà transmis sur l'invocation testée ; aucun correctif de registre supplémentaire inventé. Régressions `211d` : 58/1/0 61.81s, `validation-2t29mqnp`. Le rouge est le garde statique des constructeurs payants : `campaign_registry.rs:354` duplique le constructeur Vertex hors model_source/regime ; la campagne l'enveloppe déjà dans connect_llm_with_vertex et UN Metered. Correction coordonnée : extraire le constructeur/env canonique de model_source pour réemploi par les deux chemins, without_retry conservé, pas d'exemption/allow ni second compteur. Alignement cfg de from_banc_declaration sur son seul consommateur navigateur/Linux ; méthode d'injection interne limitée à daemon. Ajout du contrôle de réouverture native sans construction, pas de rejeu payé.

E2881c7381 : 58/1/0 64.44s, `validation-j87pmuna`. Garde des constructeurs désormais verte ; seul refus du nouveau montage de réouverture, API close sans session (`unknownSession:true`). Témoin corrigé avec vraie session ouverte, garde produit inchangée. Aucun provider/ADC appelé ; les autres58 juges sont verts, pas de qualification globale déduite avant passe finale.
