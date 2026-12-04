# La conclusion d’un même tour se répète dans le TTY

- **État** : ouvert
- **Famille** : produit
- **Gravité** : gêne la lecture et conduit l’utilisatrice à interrompre le tour
- **Atteignable en service** : oui, vérification d’un dépôt indexé dans le TTY personnel
- **Touche rag3weaver** : oui, clôture du tour et affichage
- **Pour** : TTY et architecture
- **Signalé par** : Lucie, transcription du 4 décembre

Après la vérification de l’index, une conclusion a été affichée deux fois, avec une reformulation entre les deux, puis une troisième réponse a commencé avant l’arrêt manuel. La consigne de nouvelles facultatives concerne les appels intermédiaires. Elle ne prouve aucune correction de ce défaut de clôture.

**Diagnostic et témoin.** Avec des réponses scriptées et sans dépôt professionnel, enregistrer les demandes au modèle, les appels et résultats de step_done, les événements texte et le rendu terminal. Discriminer régénération, relance du pas et double rendu du flux. Contrôler qu’un tour qui termine son travail affiche une seule réponse finale, qu’une nouvelle utile peut la précéder, qu’une vraie question suivante reçoit sa propre réponse et que l’arrêt ne produit aucun nouveau texte de conclusion. Ne pas masquer des phrases par similarité.
