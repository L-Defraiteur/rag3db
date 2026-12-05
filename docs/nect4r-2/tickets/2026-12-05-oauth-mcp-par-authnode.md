# L'OAuth du client MCP passe par l'AuthNode des connecteurs déclaratifs

- **État** : ouvert — l'OAuth du lot M2 du client MCP est codé dans `mcp_http.rs` en attendant `AuthNode` (lots K de t0w3r).
- **Famille** : produit
- **Gravité** : planification — deux codes d'OAuth à tenir tant que la convergence n'est pas faite.
- **Atteignable en service** : oui — `rag3weaver-backend mcp login <serveur>`, puis chaque appel d'un serveur MCP en http.
- **Touche rag3weaver** : oui — `src/mcp_http.rs` (`login`, `refresh`, `access_token`), et le nœud `AuthNode` de t0w3r.
- **Pour** : nect4r-2 (la bascule du client MCP) ; t0w3r-main (les capacités génériques de l'AuthNode).
- **Signalé par** : c7, 5 décembre 2026 : Lucie veut tout l'OAuth dans le format de connecteur déclaratif de t0w3r.
- **Ouvert le** : 5 décembre 2026.

## Ce que c'est

Le lot M2 du client MCP (branche `nect4r-2/05-12-2026-mcp-client-m2`) code son OAuth lui-même : découverte,
enregistrement, PKCE, échange, rafraîchissement. Lucie veut un seul OAuth pour tous les connecteurs, déclaré, dans le
nœud `AuthNode` des lots K de t0w3r. Le client MCP en est le premier client réel.

## La demande

1. **t0w3r-main reprend comme capacités génériques de l'`AuthNode`** ce que M2 a prouvé sur le vrai flux, contre un faux
   serveur local (`src/mcp_http_tests.rs`) :
   - la découverte de la ressource protégée : le `resource_metadata` du `WWW-Authenticate` d'un 401, sinon
     `/.well-known/oauth-protected-resource` (RFC 9728) ;
   - les métadonnées du serveur d'autorisation, `oauth-authorization-server` puis `openid-configuration`, chemin compris
     (RFC 8414) ;
   - S256 exigé, sinon refus ;
   - l'enregistrement dynamique du client quand aucun n'est déclaré (RFC 7591) ;
   - PKCE et `state`, la réponse du navigateur reçue sur un écouteur de la machine ;
   - `resource` à l'autorisation, à l'échange et au rafraîchissement (RFC 8707) ;
   - le rafraîchissement à l'expiration, et une fois sur un 401.
2. **Ce que l'AuthNode ajoute** et que M2 n'a pas : le rafraîchissement sous verrou (deux appels qui rafraîchissent en
   même temps), la rotation, la révocation.
3. **nect4r-2 fait passer le client MCP par l'`AuthNode`** quand K l'aura : `login`, `access_token` et `refresh` de
   `mcp_http.rs` deviennent des appels à l'`AuthNode`. Les jetons restent sous `secret://vault/mcp/<serveur>/oauth`,
   derrière le même résolveur. Les témoins de `mcp_http_tests.rs` gardent le même faux serveur.

## Les témoins

Ceux de `src/mcp_http_tests.rs` (connexion, rafraîchissement, refus sans S256 ou avec un autre `state`) passent
inchangés après la bascule. S'y ajoute celui du rafraîchissement sous verrou.

## Pour le fermer

Le client MCP n'a plus de code OAuth à lui : tout passe par l'`AuthNode`, et les témoins sont verts.
