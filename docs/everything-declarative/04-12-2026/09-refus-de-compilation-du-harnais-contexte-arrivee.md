# Arrivée : refus de compilation du harnais, aucun test joué

Même [ticket](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md).
Composition **d86658789343003428d0f69c58e04014b9bfa1aa** : réception7ef/oracle3aa,
indice3bf, TTY22cc qualifié/f610. Seul conflit MD, deux appendices conservés.
Témoin publié avant passe **ae73eeb2db58582f4cc78907a7ee9074d554903e**,
branche `codex/ed-arrival-hint-dev-04dec`, WT PC ed/04-12-2026-arrival-hint-dev.

## Accord et frontières

Archi confirme le point juste avant generate initial/retry, après options finales,
outils annoncés ET ToolChoice None/Function. Avis éphémère, sans garder une ancienne
permission. Accord documenté par Archi **94b4a035884ef2afb4ab6ed52b8b58165f322533**.
ED seul Agent/chat/glue/format_hint ; aucun second raccord Archi. Son store/récepteur
et UI restent figés, CP lecture/FileSource, TTY détection. Réserve `ajoutes` maintenue :
opts.tools peut garder un ancien outil comme ajout manuel, il faut rapprocher conseil,
catalogue et garde réelle ; ne pas corriger cette politique via un deuxième filtre.
Store::open crée des dossiers : futur READ d'indice nécessite réemploi d'une résolution
readonly unique à revoir avec Archi, pas un second Store ni un accès disque de secours.
Le présent témoin ne modifie aucun de ces points de production.

## Préparation et résultat

Le témoin doit poster une pièce sur hôte natif jetable opt-in, capturer vrai tour
CallbackLlm et GenOptions, sauvegarder avant assertion. Le juge utilise le Store
existant pour ses prérequis, sonde réellement ces octets via TTY ; cela ne prétend
pas déjà effectuer une sonde au point d'appel en production. Pas de modèle réel.
Les dépendances TTY ont été résolues offline avant gel et leur delta Cargo.lock
commité ; aucune entrée privée [[test]] CP n'existait dans ces pins, aucune supprimée.

Premier lancement : **compilation refusée**, rustc E0277,
`tools::ToolDef: serde::Serialize` non implémenté,
`src/daemon_host/arrival_format_context_tests.rs:31`.
La ligne tente json!(tools=opts.tools). C'est une erreur de capture du harnais, pas
un défaut runtime de réception/sonde/indice et **pas un test rouge joué**.

Correction ciblée IDENTIFIÉE mais NON APPLIQUÉE : mapper chaque définition vers
json!({name:d.name,description:d.description,parameters:d.parameters}) dans le
snapshot. Pas de derive Serialize ajouté au type partagé, pas d'assouplissement de
l'assertion ni changement de schéma/permissions. Une future passe devra acquérir le
vrai rouge d'absence de notice avant tout correctif du hook.

La compilation s'arrête avant toute réception, résolution de pièce, probe, génération
ou assertion du témoin. Aucune capture de modèle produite ; contrôles texte/révocation/
outil absent et ToolChoice encore NON JOUÉS. Les26verts purs ne leur sont pas prêtés.
Arrêt respecté au premier nouveau rouge : aucun correctif ni rejeu après ce refus.

## Reçus et reprise

Scope **ROUGE/code101/restes[]/nettoyé**. SDK quatre pins avant/après conformes ;
aucune bibliothèque modifiée. Aucune source octets nouvelle, opération read_file,
service, fournisseur, Vertex, quota, défaut public ou file modifié. Pas de F9/global
ou détection/réception verts réassignés. Aucun hook Agent/chat/glue/store ajouté.

[Manifeste](arrival-hint-compile-manifest.json) : **15fichiers**, SHA256
`b57e7ce06f190dd139e20d74b2c65c9f9dfb5222e6cba7a2bc9a812524a2fac7`, sous `/home/lucied/.cache/rag3weaver-build/journaux-ed/arrival-hint-context-20261204-red-v1` (PC uniquement). Source ae73 figée et propre.
Le prochain travail autorisé devra corriger le seul snapshot du harnais, publier
un nouveau SHA, puis rejouer le ciblé sous poste/common borné ; ne pas relancer ae73.
