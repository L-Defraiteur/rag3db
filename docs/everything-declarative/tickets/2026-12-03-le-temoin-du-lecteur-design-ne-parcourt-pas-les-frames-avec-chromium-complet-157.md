# Le témoin du lecteur Design ne parcourt pas les frames avec Chromium complet 157

- **État** : ouvert (3 décembre 2026)
- **Famille** : produit
- **Gravité** : bloque le témoin navigateur du lecteur avec ce navigateur ; portée produit non établie.
- **Atteignable en service** : non établi, reproduction par Playwright dans le témoin du bundle servi.
- **Touche rag3weaver** : oui, ui/ide/design-reader.test.mjs et qualification de la vue Design.
- **Pour** : everything-declarative, coordination navigateur
- **Signalé par** : ED, reprise du [ticket lecteur](../../orchestration/tickets/2026-12-02-lire-les-maquettes-dc.md).

## Observation bornée

Sur union 139390cd8254be77bba8ebd79bca30004f36a9ca, bundle rebâti et
--check vert, le témoin réel design-reader.test.mjs ouvre la route Design,
importe le fichier et affiche son nom et le téléchargement, puis échoue
à trouver le bouton Suivant dans l'iframe imbriquée (4 secondes).
CHROME_BIN=/usr/bin/chromium, version résolue Chromium 157.0.8103.38.
Les sondes externes instrumentent le même témoin, sans modifier le bundle :
srcdoc présent et correct dans le DOM, frame enfant vide dans le relevé
Playwright ; pas d'erreur CSP capturée. Les 503 du petit serveur concernent
les routes d'hôte qu'il refuse volontairement et ne prouvent pas cette cause.

Contrôle minimal srcdoc et contrôle imbriqué avec la politique exacte :
passent avec Chromium complet et headless-shell. Le même témoin du bundle,
avec les mêmes assertions, passe intégralement avec le headless-shell
installé 1217, préféré également par le harnais natif navigateur.rs.
Cela borne une différence d'exécution mais n'établit pas la cause précise,
ni une correction produit, ni un verdict universel sur Chromium complet.
Aucun délai augmenté, assertion supprimée, permission ou politique assouplie.

## Preuves et suite

PC : journaux-ed/design-reader-union-20261203-r3/continuation/design-browser.log
et diagnostic/{browser.log,browser-v2.log,control.log,nested.log,headless.log},
sondes externes conservées avec leurs scopes. Les premiers échecs de recette
(CHROME_BIN omis) sont distincts et conservés aussi.
La résolution actuelle de l'exécutable n'est pas présentée comme une capture
/proc/exe du processus Chromium complet terminé.

Suite à autoriser séparément : capturer le cycle de navigation/attachement
CDP et comparer le témoin en contexte HTTP, sans modifier ses assertions.
Ne pas clore sur le seul vert headless ; préserver le chemin opaque/sandbox,
les boutons imbriqués et l'identité des octets téléchargés.
