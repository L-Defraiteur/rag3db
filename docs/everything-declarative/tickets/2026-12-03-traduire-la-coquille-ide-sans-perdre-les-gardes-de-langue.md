# Traduire la coquille IDE et compléter ses gardes de langue

- **État** : ouvert, diagnostic et témoins à préparer le 3 décembre 2026.
- **Famille** : produit
- **Gravité** : l'IDE annonce anglais mais sa coquille reste française ; deux engagements L0 manquent.
- **Atteignable en service** : oui, navigation, bandeaux et sélecteur de langue.
- **Touche rag3weaver** : oui, coquille main.tsx et infrastructure i18n existante.
- **Pour** : everything declarative
- **Signalé par** : reprise Lucie du 3 décembre et découpage ED/c7 validé le 2 décembre.

Contrat et provenance : rapport03-12/01-plan-langues-et-reprise-l1.md.
L1 seulement : navigation et textes de main.tsx ; L2-L6 et Usage séparés.
L0 : parité/persistance acquises, mais noms de langues invisibles et absence
de garde des textes JSX/attributs en dur. Le cache local masque potentiellement
une absence de persistance hôte dans le seul témoin de reload : le vider avant
la lecture de contrôle, sans changer l'identité ni simuler la route.

Prévu : publier les témoins, vrais rouges sous poste, puis traduire par t()
et catalogues communs, compléter le sélecteur nommé et la garde AST TypeScript
sans nouvelle dépendance. Liste explicite des vues non migrées, raccourcie à
chaque lot ; pas d'exception globale pour une chaîne française. Conserver les
contenus agent/hôte (L5), routes, sélecteurs DOM et comportement du flux.
Rebâtir le bundle sur PC, anglais puis français dans la même page, préférence
hôte après reload/cache vidé ; attestation exacte puis dépôt selon procédure.
Aucun run ou vert anticipé à l'ouverture du ticket.
