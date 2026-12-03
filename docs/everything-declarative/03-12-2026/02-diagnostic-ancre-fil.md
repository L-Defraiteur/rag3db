# Ancre de tâche : tentative unique avant montage du message

Mandat Lucie : diagnostic du rouge navigateur M1 du 3 décembre03:27:33,
pendant l'attente Usage. L1 reste figé sur3fc49f327a ; aucun changement de file,
rejeu navigateur, Rust, service ou correctif UI dans ce lot documentaire.

## Bruts et comparaison

Train ad59a58577, pusher-20261203-031313-670-memoire-secret-fields-m1 :
116 succès/1 échec/0 ignoré, navigateur.log542. Le message nommé par le hash
existe et son texte est vérifié ; seule dataset.lit=true n'est pas observée.
L'instruction suivante n'est pas envoyée. Isolés automatiques : deux rouges
26,16s et24,47s, un vert2,63s ; pas un verdict auteur ni une innocence de M1.
Aucune causalité propre à Secret Fields n'est établie.

Archi cd41f92082d74d3b75d74775352ef51dfec01b84 avait la même signature dans
le train e3a9cc4f23. Ses trois fichiers pertinents Thread.tsx, TaskThread.tsx
et hive_task_thread_tests.rs sont inchangés entre les deux trains. Ancien
journal conservé/SHA ee839f763a4007201ad875bc7c4f57bdfa2c8f6d9e275fde903175f2ef7d2209.
L'autre refus de sept onglets et la fermeture d'une carte d'accord sont des
conditions différentes ; les deux témoins de carte d'accord étaient verts.
Le ticket Archi a été clos pour FD/PR1222, pas pour l'ancre ; Archi confirme
n'avoir aucun ticket d'ancrage dédié ni édition active de Thread/useAnchor.

## Ce que les piles permettent réellement de dire

Le support PR1197 est dans l'ascendance du train (eb4f64f243e26ea586ee9addf61daf41aa92cde1).
Le témoin a_request_in_flight_past_its_bound_leaves_the_host_stacks_in_the_journal
passe. L'unique capture « [navigateur] … piles de l'hôte » du journal concerne
sa route volontaire /ide/temoin/bloquee, seuil raccourci à2s ; c'est un contrôle
de l'instrumentation, pas une pile de l'échec de surbrillance.

En production du témoin, la capture attend une requête en vol >30s. Ici la
condition DOM finit sur20s de calme, en_vol=[], sans erreur relevée, et les
réponses du fil reviennent HTTP200. L'absence de pile associée n'établit ni
absence de blocage global ni causalité moteur ; le déclencheur n'a simplement
pas de requête lente à capturer pour cette assertion.

## Mécanisme de la course

useAnchor installe une tentative à150ms et un écouteur hashchange. Si l'élément
n'existe pas à la tentative, retour immédiat : aucune observation du montage
ultérieur, aucun nouvel essai. TaskThread appelle le hook dès son montage ;
les items n'existent qu'après fetch/JSON/setItems. Le hash de navigation reste
identique lorsque le message arrive. La classe data-lit dépend de cet attribut.

| Rouge | Première lecture thread : départ/durée HTTP (ms) |
| --- | --- |
| Train M1 | 55/208 ; seconde58/207 |
| Isolé1 | 66/220 ; seconde68/219 |
| Isolé2 | 63/223 ; seconde66/221 |

Ces durées sont compatibles avec une tentative avant disponibilité du DOM.
Elles ne mesurent pas la pose effective du timer, sa dérive, le commit React
ni le début/fin d'une éventuelle surbrillance. Une expiration des2500ms avant
lecture, ou un remplacement du nœud, restent impossibles à exclure historiquement.

## Sonde discriminante, pas qualification UI

Le corps exact exporté du hook est extrait par AST TypeScript, puis exécuté
avec horloge et DOM simulés. Source Thread-ad59 SHA256
d18bd58dc2d94a18fa9b427a9d86033e59a8c06e9d85f41467cf4d6a20b11347.
Script publié AVANT exécution : probe-anchor.mjs, commit5f8494468c.
Sous poste CPU32GiB, timeout60s, Node système et TypeScript déjà verrouillé :

- nœud disponible à100ms : tentative150ms, scroll et data-lit=true ;
- nœud disponible à200ms : tentative150ms manque, zéro scroll spontané
  jusqu'à3000ms, même si le nœud existe désormais ;
- hashchange ensuite : le même nœud est trouvé, scroll et data-lit=true.

Verdict CONTROLLED_MECHANISM_OBSERVED_NOT_UI_QUALIFICATION. Cela démontre une
course intrinsèque de la primitive ; ce n'est pas une capture du timer historique,
un test de correctif, ni un verdict navigateur vert. Le corps n'est pas réécrit
pour la sonde ; le SHA de source est exigé avant transpilation. React, le DOM
et les échéances sont simulés explicitement, pas présentés comme une vraie page.

## Preuves et suite bornée

40 fichiers PC/local réhachés identiques. Paquet
journaux-ed/highlight-diagnostic-20261203-1/manifest-final.json SHA256
4c91a3fcc8e52095aaa1ee7661bea1340f79f020e709cee9b4d6205bc92f7150.
Il conserve les28 premiers fichiers avant rotation, les sources exactes,
la comparaison e3a9, les timings extraits et la sonde/résultat/stderr.
Préparation initiale refusée avant exécution : objet cd41 absent du Git PC,
ticket extrait du Git local puis copié ; erreur de préparation conservée.

[Ticket dédié ouvert](../tickets/2026-12-03-une-ancre-de-fil-peut-manquer-un-message-monte-apres-sa-tentative-unique.md).
Prochaine preuve utile, si correctif engagé : vrai navigateur avec message
volontairement monté après la tentative initiale, instrumentation de l'ordre
(montage/tentative/attribut/expiration), rouge avant fix. Puis primitive liée
au montage effectif ou à l'observation du nœud et au hash, cleanup borné.
Ne pas augmenter150ms/les délais ni rejouer le train en espérant un vert.
Aucun de ces changements produit n'est réalisé par ce diagnostic.
