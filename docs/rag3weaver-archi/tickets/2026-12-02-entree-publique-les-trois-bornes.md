# Entrée publique : les trois bornes

- **État** : ouvert, le 2 décembre 2026
- **Famille** : produit
- **Gravité** : haute avant toute ouverture. Une entrée publique sans ses bornes laisse n'importe qui dépenser sans
  limite sur nos modèles.
- **Atteignable en service** : non aujourd'hui (rien n'est ouvert au public) ; oui dès qu'une entrée l'est
- **Touche rag3weaver** : oui (le registre de dépense `usage_ledger`, le plafond d'essai `daemon_host/trial.rs`, les
  bornes des sous-tours de l'équipe (B2), l'entrée HTTP de l'hôte)
- **Pour** : archi
- **Signalé par** : l'orchestrateur, d'après la règle des dépenses fixée par Lucie le 2 décembre 2026

## La règle

Nos démos vont au bout, sous un gros plafond (10 $ par jour sur l'hôte de démo). **L'entrée publique**, pour les
personnes qui essaient cinq minutes, aura trois bornes :

1. **un débit limité par adresse IP** (des requêtes par minute) ;
2. **un seuil de dépense par utilisateur et par jour** ;
3. **un seuil de dépense global par jour**, toutes personnes comprises.

## Ce qui existe déjà, et la mécanique commune

- Le **plafond d'essai** (`templates/billing/trial.json`) somme le registre de toute l'instance depuis une date, au
  tarif, et arrête la tâche après son pas.
- Le **registre par hôte** (`with_ledger`) et la **signature des appels** (agent, session, run) disent qui a dépensé.
- Les **bornes des sous-tours de l'équipe** (B2, en cours) appliquent `max_usd` par la somme des appels signés du
  sous-tour.

Les trois bornes doivent être **la même mécanique** : une somme d'appels signés, filtrés par une clé (l'utilisateur,
le jour, l'instance), comparée à un seuil déclaré dans une table, avec un arrêt propre (le pas en cours finit) et un
résultat lisible (« la limite du jour est atteinte : 0,50 $ »), jamais une panne muette. Le débit par IP est la seule
qui ne passe pas par le registre : un compteur par fenêtre, à l'entrée HTTP, refusé avant tout appel de modèle.

## Ce qu'on attend, avant d'ouvrir quoi que ce soit

- Une table déclarée (`templates/billing/public.json` ou dans celle de l'essai) : le débit par IP, le seuil par
  utilisateur et par jour, le seuil global par jour, et la monnaie ; absente, l'entrée n'est pas publique.
- Une identité d'utilisateur à l'entrée publique (sans compte : une clé de session signée), portée dans la signature
  des appels (`Caller`).
- Les témoins : un utilisateur qui passe son seuil du jour s'arrête et le lit ; un second utilisateur continue ; le
  seuil global arrête tout le monde ; une adresse IP au-delà de son débit est refusée avant tout appel de modèle.
