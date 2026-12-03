# Juger la concession réelle sans imposer le script des doubles

- **État** : ouvert — distinction identifiée en lecture source avant toute dépense concession
- **Famille** : produit
- **Gravité** : éviter un faux rouge ou un verdict prêté au produit sur un parcours réel correct
- **Atteignable en service** : non pour ce juge de banc ; concerne la qualification du parcours produit
- **Touche rag3weaver** : oui, juge de banc et extraction des reçus réels
- **Pour** : Banc ; contrat du juge partagé à coordonner avec TTY sans édition concurrente
- **Signalé par** : Banc, reprise du premier film concession qualifié5279599f28

Parent équipe : 2026-12-02-deux-agents-terminent-une-petite-tache-dans-l-ide.md.
Lien : [capture partagée](2026-12-03-filmer-la-concession-dans-le-fil-ide.md).

## Constat source

judge_complete du helper8a4 vérifie le scénario scripté complet : résultats aux
positions9/12/18, première requête volontairement limitée puis retour correctif,
et présence d'un prompt précis « Corrige le filtre ». Ces assertions sont utiles
pour son témoin déterministe. Elles ne doivent pas devenir l'oracle d'un modèle
réel qui produirait directement un filtre correct ou un chemin plus court.
La donnée attendue reste STRICTEMENT attendu-sur-demande.json, SHA27b7e53d506dbd8ed9e3df2b96206efaaaac209ce5617e3521ca12e241b9fc8c,
côté juge uniquement. Aucun statut ni résultat du juge fourni aux agents.

## Critère avant la future tentative réelle

Séparer la validation du scénario scripté de l'oracle métier : filtre et fiches
sur les mêmes données, prix HT/TTC et hybrides, inconnu ≠ zéro, preuves et clôture
quand elles sont effectivement demandées. Consommer les reçus des vrais outils,
associés par tool_call_id et protocole réellement annoncé ; ne pas supposer
les positions du vecteur ni imposer un détour ou une erreur au modèle.
Comparer le parcours réel au chemin de référence, accepter une variante plus
courte correcte et signaler les étapes non prouvées. Le produit doit lui-même
annoncer son résultat, le juge ne l'ajoute ni au fil ni aux tickets.
Prévoir un témoin positif plus court correct et un négatif prix/inconnu faux.
Conserver le juge strict actuel pour son scénario scripté, sans lui emprunter
un vert de parcours réel. Pas de nouvel appel payé pour qualifier ces juges.
