# La conclusion d’un même tour se répète dans le TTY

- **État** : en cours — correctif rendu qualifié sur branche ; intégration non vérifiée
- **Famille** : produit
- **Gravité** : gêne la lecture et conduit l’utilisatrice à interrompre le tour
- **Atteignable en service** : oui, vérification d’un dépôt indexé dans le TTY personnel
- **Touche rag3weaver** : oui, clôture du tour et affichage
- **Pour** : TTY et architecture
- **Signalé par** : Lucie, transcription du 4 décembre

Après la vérification de l’index, une conclusion a été affichée deux fois, avec une reformulation entre les deux, puis une troisième réponse a commencé avant l’arrêt manuel. La consigne de nouvelles facultatives concerne les appels intermédiaires. Elle ne prouve aucune correction de ce défaut de clôture.

**Diagnostic et témoin.** Avec des réponses scriptées et sans dépôt professionnel, enregistrer les demandes au modèle, les appels et résultats de step_done, les événements texte et le rendu terminal. Discriminer régénération, relance du pas et double rendu du flux. Contrôler qu’un tour qui termine son travail affiche une seule réponse finale, qu’une nouvelle utile peut la précéder, qu’une vraie question suivante reçoit sa propre réponse et que l’arrêt ne produit aucun nouveau texte de conclusion. Ne pas masquer des phrases par similarité.

## Premier constat TTY sur luciepc — 4 décembre

Témoin natif existant à un step_done vérifié :1/0/0 2,40s, validation-8nmq1lpe,
fin utile "fait sans plan". Nouveau témoin rendu67b4b778ed, branche isolée
codex/tty-repeated-conclusion-diagnostic-04dec :0/1/0, rc101. Une production locale
scriptée/une conclusion, un Token, un RunFinished ; si host_copy précède le token,
une occurrence historique ET une occurrence en zone vivante. L'ordre token puis
copie passe. Premier oracle historique seul889aa32 était incomplet ; compter aussi
en_cours révèle le rouge. Aucun correctif produit, arrêt au premier rouge.

Cela discrimine un double affichage possible sans nouvelle génération dans cette
fixture synthétique, pas la cause du signal de Lucie (aucune trace personnelle
consultée). Reformulation/troisième réponse non expliquées par ce seul témoin.
Rapport docs/tty/04-12-2026/07-diagnostic-conclusion-repetee.md : bruts PC,
mécanisme, limites et prochaine preuve native inter-sujets. Note utile/question
suivante/arrêt restent non joués. Pas de déduplication par similarité, de Sairen,
modèle réel, déploiement ni modification runtime partagé. Ticket reste ouvert.

## Suite avec hôte et transport locaux réels

Sources5dbfcc6b3b/755ef61ac3, rapport TTY07 complété. Vrai hôte HTTP+SSE, génération
seule doublée :1/0/0 2,71s, validation-2lako_vj. Un appel modèle, un step_done réel,
304fragments,315trames, une copie host_copy, fin "fait sans plan" ; tokens reçus
identiques au texte émis. Ordre natif observé : tokens AVANT copie, pas de répétition.

Relais TCP/SSE local de TEST vers vrai client flux+Vue, mêmes enveloppes comparées :
ordre capturé→1affichage ; ordre contrôlé retardant tous les Token après host_copy
→2affichages.0/1/0 0,06s, rc101, premier nouveau rouge conservé, arrêt sans correctif.
Une génération/clôture unique peut donc produire deux affichages sous cet ordre,
mais cet ordre n'est PAS démontré sur le multiplexeur natif non modifié. Historique
Sairen/personnel non consulté ; reformulation/troisième conclusion non attribuées.
Bruts natifs, ordres et snapshots visibles privés PC dans conclusion-repetition.
Aucun flux/clôture partagés modifiés ; coordonner Archi avant diff. Ticket ouvert.

## Correctif rendu borné, puis premier rouge de non-régression

17ecc4d8ad : si host_copy précède les tokens, association au seul run agent connu
du tour et présentation de ses tokens tardifs supprimée dans la vue seulement.
Identités/provenance conservées ; aucune similarité ni flux/clôture partagés modifiés.
1/0/0 contrôles deux ordres, réponses identiques dans deux tours et arrêt ; relais
TCP natif capturé1/0/0, un affichage dans les deux ordres (315payloads inchangés).

Tête08f9eacc94 borne aussi copie étrangère/ambiguë : ne pas masquer une autre
occurrence. Suite TTY202verts/1échec/0ignoré, un opt-in privé filtré. Premier nouveau
rouge every_theme_colours_its_circle_cells : oracle confond ⬢ du halo et du cœur ruche,
couleurs observée/attendue concordent avec ces rôles. Aucun défaut produit attribué.
Arrêt sans rejeu/correction après ce rouge, ticket couleur TTY séparé créé.
Rapport docs/tty/04-12-2026/08-copie-conclusion-par-occurrence.md contient preuves,
limites d'association sans run natif dans la copie et reprise. Relais testé17ecc4,
pas retransféré à08f9, aucun vert global/intégration ni correctif Sairen prétendu.

## Tête exacte qualifiée après correction du juge ruche

Source580b30c958 : seul juge de couleur corrigé par position/rôle, attentes couleurs
inchangées. Ciblé1/0/0 ; suite TTY203/0/0 puis relais ciblé1/0/0 sur la même tête,
un affichage dans les deux ordres, sans ignoré dans les suites demandées. Contrôles
réponses identiques en tours distincts et arrêt inclus dans203. Cargo.lock privé
inchangé. Rapport TTY09-juge-ruche-et-tete-tty-qualifies.md, anciens rouges préservés.
Aucun nouveau rouge. Qualification locale seulement, pas d'intégration ni attribution
à l'historique Sairen ; ordre retardé contrôlé toujours distingué de l'ordre natif.
