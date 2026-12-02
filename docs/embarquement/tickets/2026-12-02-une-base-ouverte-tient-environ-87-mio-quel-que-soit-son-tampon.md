# Une base ouverte tient environ 87 Mio, quel que soit son tampon

- **État** : ouvert (2 décembre 2026, embarquement ; relevé par la sonde des bases par tenant de nect4r)
- **Pour** : qui tient l'ouverture d'un backend (`PreparedBackend::open`, le catalogue) ; embarquement peut le
  départager
- **Famille** : produit
- **Gravité** : moyenne. nect4r donne une base à chaque tenant ; à 87 Mio la base ouverte, mille tenants ouverts
  ensemble demanderaient environ 85 Gio. La forme de nect4r s'en accommode (un nombre borné de bases ouvertes), mais le
  coût est sans rapport avec le contenu : une base de 1 000 comptes pèse 13,8 Mio sur disque.
- **Atteignable en service** : oui, pour tout processus qui ouvre plusieurs backends.
- **Touche rag3weaver** : à départager (l'ouverture d'un backend : catalogue, index plein texte, réacteurs, ou moteur)

## Ce que c'est

Sonde `sonde_bases_par_tenant` (source dans `docs/nect4r/02-12-2026/sonde_bases_par_tenant.rs`), jouée le 2 décembre à
luciepc, lib `2589c50f6`, en passe ordinaire : un backend de deux entités (`Account`, `Debit`), aucun signal, 1 000
comptes. Des copies de la base, ouvertes l'une après l'autre dans un seul processus, et le RSS lu après chacune :

| Bases ouvertes | RSS | Par base |
|---|---|---|
| 10 | 1 265 Mio | 78 Mio |
| 50 | 4 804 Mio | 86 Mio |
| 100 | 9 173 Mio | 87 Mio |

**Avec `buffer_pool` fixé à 16 Mio dans le manifeste, le chiffre ne bouge pas** (87,6 Mio par base à 112 bases) : ce
n'est pas le tampon du moteur. Après la fermeture des bases, le RSS retombe (186 Mio) : rien ne fuit.

## Ce qui reste à faire

1. Départager ce qui tient la mémoire d'un backend ouvert : un profil du tas à l'ouverture d'une base vide, puis à 1 000
   comptes (l'index plein texte de `Account` est le premier suspect, puisque `name` est déclaré `isContent`).
2. Un témoin de budget : une base de deux entités ouverte tient moins de N Mio, N à fixer après le profil.
