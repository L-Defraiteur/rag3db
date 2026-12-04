# Arrivée : premier rouge fonctionnel de l'indice

Même [ticket](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md).
Source **f2751b54ee45b1a61fe1c7003a6f51396bd4d682**, branche codex/ed-arrival-hint-dev-04dec.
Même exact, juge inchangé : snapshot ToolDef corrigé08b4 puis seule clé data_base64
corrigée f275. Les deux refus de montage ae73/08b4 sont conservés (d68b/c886), pas
repeints. Aucun autre montage corrigé ni hook produit ajouté pendant cette passe.

## Observation qui discrimine le produit

Compilation réussie ; **0 passé / 1 échec / 0 ignoré**, rc101, **1.68s**.
L'assertion finale échoue : `actual generation has no verified-format advice`.
Les prérequis sont passés et leurs valeurs écrites avant assertion :

- vraie post_to_teammate sur hôte natif jetable opt-in, pas injection d'un reçu ;
- pièce synthétique reçue dans le workspace effectif de la tâche : **1387octets**,
  SHA256 **7d6df1746542d5302854748d7a95a134fb5027e984cdc36b6fa5be07839d36d9** ;
- résolution via le Store existant, scope/version vérifiés et octets exacts ;
- vraie sonde TTY sur ces octets : **XlsxContainer**,2356octets effectivement lus
  (lectures répétées comptées, distinct de la taille1387) ; MIME déclaré octet-stream,
  pas substitué à la reconnaissance. La sonde du juge établit le prérequis : aucun
  appel de détection dans le runtime du tour n'est encore prétendu ;
- vrai CallbackLlm atteint via la boucle hôte : contexte12355octetsUTF8, chemin reçu
  présent, **42outils** dans CETTE génération, ToolChoiceAuto ;
- **backend_templates offert**, read_file offert ; describe_document/read_document
  absents. Aucune capacité lecteur inventée à partir de la bibliothèque TTY ;
- **aucun indice de format** dans ce contexte réellement remis au modèle.

Le modèle scripté capture avant de renvoyer une erreur terminale contrôlée
scripted_capture_stop ; aucun fournisseur, action outil automatique ou réussite
métier simulée. L'assertion de test, pas cette terminaison de fixture, porte le rouge.
La réception n'est pas rejouée au navigateur ; l'oracle HTTP d'Archi reste distinct.

## Diagnostic et arrêt

La couture locale pure3bf n'est raccordée à aucun point de génération : réception,
source/probe du juge et visibilité de la découverte sont établies, avis absent dans
la génération réelle. C'est le premier rouge produit de ce témoin, pas un défaut
supplémentaire de montage. **Arrêt sans correctif ni rejeu**. Texte sans indice,
révocation, collision et ToolChoiceFunction/None n'ont pas été joués ici.

L'accord Archi94b4 sur le point et la réserve `ajoutes`/révocation restent conservés.
Avant correctif, résolution Store readonly unique à faire relire : ne pas appeler
open pour lire un indice absent, ne pas contourner FileSource. CP49917 reste hors de
cette composition ; pas de deuxième capacité d'octets ni déclencheur read_file ajouté.
Audit8chemins runtime/UI/agent/chat OID identiques à7ef ; pas de changement caché du
récepteur ou de la boucle sous le témoin. Aucun ancien vert global transféré.

Scope final **ROUGE/code101/restes[]/nettoyé**. [Reçus](arrival-hint-functional-red-manifest.json)
**21fichiers**, SHA256`809a63c3ddf42b8a0d242e60334577590c42eef981bc44970b2aeed01728b32c`, sous `/home/lucied/.cache/rag3weaver-build/journaux-ed/arrival-hint-context-20261204-red-v3` sur PC.
Captures : receipt.json, source-and-probe.json, actual-generation.json, observation-summary.json.
Pas de copie tablette, service, modèle réel, déploiement ou dépôt en file.
