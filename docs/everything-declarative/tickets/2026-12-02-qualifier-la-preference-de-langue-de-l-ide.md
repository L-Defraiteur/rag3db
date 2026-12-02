# Qualifier la préférence de langue gardée par l'hôte

- **État** : en cours, reprise le 2 décembre 2026 après le départ donné par Lucie.
- **Famille** : produit
- **Gravité** : planification ; débloque la langue anglaise par défaut et le choix français conservé.
- **Atteignable en service** : oui, par GET/POST /ide/preferences après intégration du lot.
- **Touche rag3weaver** : oui, daemon_host/preferences.rs et route IDE.
- **Pour** : everything declarative ; nect4r-main dépend de cette route pour i18n.
- **Signalé par** : rapport ED du 2 décembre, section Reprendre ; départ Lucie du 2 décembre.

Source ed-ide-preferences2619363d0224c20d4bea15db5cc83f9f22f0d5f9.
Rouge f38984bf28aa8c679ba41a9db1934c48c4b4d20b observé dans
journaux-ed/types-langue1-rouge1.out : le choix fr relu rend None.
La passe suivante a été arrêtée à la pause (SIGTERM15, pas OOM) ; aucun
verdict vert ou échec produit n'en est déduit.

Reprise ciblée sur luciepc dans ed/02-12-2026-ide-preferences, propre et exact,
target propriétaire existant target-ed-langue1-nav-1826 (2.55Go au départ,
marqueur exact, aucun processus attribué avant reprise). Pas de création
d'un target par essai, ni utilisation du target du pousseur. Sous poste cpu32G,
timeoutglobal3000, témoinlib900 puis attestationfeatures2400 bornés par l'outer.
Logs neufs journaux-ed/reprise-langue-20261202-1, états privés frères,
libfc64 épinglée. Aucun service partagé/provider/hôte de démo modifié.

Fin attendue : témoin1/0/0 et CHECK_FEATURES VERT8/8 sur la tête exacte ;
dépôt au pousseur en suite lib, PR fusionnée/ancêtre de master, puis informer
nect4r-main. Au premier rouge, diagnostic avant toute nouvelle exécution.
