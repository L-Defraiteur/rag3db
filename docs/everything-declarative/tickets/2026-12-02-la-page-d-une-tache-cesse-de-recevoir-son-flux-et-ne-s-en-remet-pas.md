# La page d'une tâche cesse de recevoir son flux et ne s'en remet pas

- **État** : ouvert (2 décembre 2026), session everything declarative, vu en jouant le parcours de démo.
- **Gravité** : défaut de parcours. La page d'une tâche finie disait encore « en attente du modèle … depuis 249 s » : ni
  le fil, ni la conclusion, ni la fin de la tâche ne sont venus. Un rechargement rend tout.
- **Atteignable en service** : oui, vu une fois sur l'hôte de démo, dans un onglet ouvert depuis des heures.
- **Touche rag3weaver** : oui (le flux de l'IDE, `ui/ide/src/views/TaskThread.tsx`).
- **Famille** : produit

## Ce que c'est

Le 2 décembre à 7 h 50 (heure de luciepc), sur l'hôte de démo (master 321abd921c) : une tâche lancée, sa page ouverte.
La page a montré « en attente du modèle » avec ses secondes, puis plus rien n'est venu. L'hôte, lui, avait fini la tâche à
7 h 51 min 19 s (`GET /ide/teammate` : `running: false`, 12 appels, la conclusion dans la boîte). À 7 h 54, la page comptait
encore. Rechargée, elle a montré le fil entier et la conclusion. Le compteur avançait, la page vivait : c'est le flux
(`onEtat`, les événements de l'hôte) qui ne livrait plus rien, sans que la page le voie.

## Ce qu'il faudrait

Que la page sache que son flux est muet (aucun battement depuis N secondes) et se recharge seule, ou relise l'état de la
tâche à intervalle tant qu'elle la croit en marche ; et qu'elle le dise (« connexion perdue, je relis »). Un témoin : un
flux coupé par l'hôte pendant une tâche ; la page montre la fin de la tâche sans rechargement.
