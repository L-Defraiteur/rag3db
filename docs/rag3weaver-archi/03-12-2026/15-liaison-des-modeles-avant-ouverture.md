# Liaison des modèles avant ouverture — revue de frontière

## Reprendre

PC uniquement, WT `~/git_workspaces/archi/03-12-2026-backend-model-binding`, branche `cx-archi-backend-model-binding-ro-03dec-r1`, base documentaire `c1dec112c28bd9cb421abeeb9bd54f592421c8b0`. Lecture du produit exact `359d311056`, pas de run ni correctif runtime dans cette revue. Banc conserve seul le lancement, TTY le helper/fixture, Archi la frontière runtime.

Ticket porteur [connexion avant capture](../../banc/tickets/2026-12-03-le-profil-vertex-se-connecte-a-l-ouverture-avant-la-garde-capture.md). Son rouge natif reste celui de Banc, pas une preuve rejouée ici. Aucun ADC à fournir pour contourner ce refus.

## Deux portes distinctes confirmées

1. `DaemonHost::open_slot` appelle son `Opener(PreparedBackend)` ; l'ouverture standard finit dans `PreparedBackend::open_with_reason`. À `backend.rs:3811`, `models.llm` est directement envoyé à `model_source::connect_llm`, puis installé dans le catalogue. `Backend.llm` et `build_services` reprennent cet Arc. Les fabriques chat/named pourtant installées avant Arc/se_connaitre ne sont jamais consultées par cette porte. Remplacer le service **après** ouverture ne peut empêcher la construction ADC déjà tentée.
2. `chat_state` (`daemon_host/chat.rs:680`) appelle `llm_du_chat` pour lire name/context_len. Selon choix explicite, rôle large ou défaut, cela appelle `ModeleNomme` ou `ChatModel`. Une simple ouverture de page peut donc appeler la fabrique ; une fabrique gardée doit être paresseuse jusque generate, y compris pour cette lecture de métadonnées. Le snapshot TTY évite ce chemin ; cela ne qualifie pas le vrai GET IDE.

`Llm` permet déjà une façade : `name`, `context_len`, `generate`. L'extension d'ouverture avec `embedder_factory` est un précédent d'injection, pas une fabrique LLM existante. `Opener` est un constructeur de DaemonHost ; le remplacer entièrement pour ce cas recopierait la politique d'ouverture au lieu de composer une liaison de service.

## Petit raccord proposé — NON implémenté

Une liaison runtime de service modèle **avant** l'Opener, prenant la source déclarée sans la modifier, peut être portée par PreparedBackend jusqu'à l'installation du service `llm`. L'hôte injecterait la fabrique source déjà gardée de sa campagne ; sans injection, le comportement standard reste explicite. API exacte et reprise par `prepared()`/réouverture à fixer avant code : aucun nom d'API livré par cette note.

L'objet installé doit exposer les métadonnées déclarées sans construire le fournisseur. À generate, la fabrique gardée contrôle capture, campagne, source et identité réelle avant toute invocation. L'identité déclarée n'est pas celle d'un Callback renommé. La façade n'ajoute ni compteur ni réservation ; un seul MeteredLlm/Ledger est conservé. Scope est celui de l'invocation et du thread transmis, jamais celui figé lors de la première construction de l'hôte. Une mise en cache ne doit pas conserver une autorité de premier appel. Aucun effacement tardif de models.llm ni fallback provider implicite.

Les fabriques des rôles et celle du service backend doivent recevoir la même autorité de campagne. Injecter seulement le chat laisse les graphes nus ; injecter seulement le backend ne suffit pas pour le GET chat_state. Une source non couverte refuse explicitement au lieu de joindre un client brut.

## Témoin préalable et contrôles à matérialiser

Le rouge Banc existe. Avant implémentation, compléter un témoin natif hermétique avec constructeur espion refusant toute entrée avant garde : ouvrir backend, appeler vrai chat_state/GET UI et lire nom/contexte doivent garder constructeur=0. Sans capture/inventaire autorisé, appeler le **service LLM du vrai graphe** et les fabriques chat/named refuse, constructeur=0/HTTP=0/réserve=0. Avec reçu local admissible, le double construit après admission seulement et la génération traverse une unique réservation/solde et les mêmes Caller/ancestor_runs. Contrôler autre Scope au second appel/thread, réouverture backend, mauvaise source/identité, absence de repli, refus capture. Aucun SDK réel ni appel payé requis pour ces juges. Le prévol réel reste Banc et distinct de ces preuves.

## Limites

Cette note n'ajoute pas la primitive, ne fait pas passer le rouge 359d et ne lève pas le blocage de lancement. Aucun secret, credentials ou environnement provider consulté. Aucune commande projet, copie de preuve, archive ou construction sur tablette.
