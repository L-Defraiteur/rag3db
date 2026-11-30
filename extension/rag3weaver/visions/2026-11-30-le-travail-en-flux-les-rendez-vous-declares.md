# Le travail en flux, les rendez-vous déclarés

30 novembre 2026. Lucie : « on a dit « de nuit », mais abstrayons ce concept : une deadline ? toujours en flux ? le matin,
le soir, le vendredi, le lundi… imaginons une vraie équipe de dev qui travaillerait aussi la nuit ». « La nuit » et « le
récap du matin » sont notre cas à nous, pas un concept du produit.

## Trois choses distinctes

1. **Le travail est toujours en flux.** Une équipe d'agents n'a ni nuit ni matin : les tickets avancent sur le board au
   fil de l'eau. Les sessions ne dépendent pas de la personne qui leur parle et ne se passent pas la main entre deux
   équipes : il n'y a pas de « relève » entre agents.
2. **Ce qui a un rythme, ce sont les rendez-vous avec les humains**, déclarés par projet :
   - **les cadences** : un point chaque matin, un bilan le vendredi, une démo en fin d'étape, des notes de version ;
   - **les échéances** : « la page des véhicules pour le 15 », avec des points d'étape et une alerte dès qu'elle est
     menacée, pas le jour même ;
   - **l'urgence** : un vrai blocage prévient tout de suite la bonne personne, sans attendre un rendez-vous (la
     notification de l'équipier, déjà là).
3. **« Depuis ta dernière visite »** : le récapitulatif est relatif à la personne qui lit, pas à l'heure. Qu'elle revienne
   après une nuit, un week-end ou deux heures, elle reçoit ce qui s'est passé depuis qu'elle a regardé, à la bonne
   taille. C'est la forme générale du « récap du matin ».

## Dans le produit

- Le board en flux continu, comme aujourd'hui.
- **Un rendez-vous est un graphe déclaré** : un nœud déclencheur (une horloge, un événement comme « un jalon atteint » ou
  « dix tickets fermés », une échéance), un graphe qui rédige (récapitulatif, démo avec captures, notes de version),
  puis un canal (l'IDE, un mail, un salon de discussion), pour un public (l'utilisatrice, l'équipe, un client). Une
  équipe le règle à son rythme, sans recompiler.
- **« Depuis ta dernière visite »** s'ouvre avec l'IDE : la planche « Le matin » de la maquette, renommée.
- **Les échéances** ont leurs points d'étape et leur alerte de risque.

## Les briques

| Brique | Rôle |
|---|---|
| ○ `ScheduleTriggerNode` | une horloge déclarée (chaque soir à 18 h, le vendredi), qui lance un graphe |
| ○ `EventTriggerNode` | un événement de la ruche (jalon, nombre de tickets fermés, échéance proche) |
| ○ `DigestSinceNode` | ce qui s'est passé depuis un instant (la dernière visite d'une personne, le rendez-vous d'avant) : tickets, lots, notices, captures |
| ○ `DeliverNode` | un canal déclaré : l'IDE, un mail, un salon |
| ○ table `rendezvous.json` | les rendez-vous d'un projet : déclencheur, public, forme, canal |
| ✓ la notification de l'équipier | l'urgence |
