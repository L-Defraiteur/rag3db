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
