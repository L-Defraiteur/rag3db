# LockBusy au revert_to : le verrou de l'écrivain tenu par un enfant forké

- **État** : corrigé ; PR lucivy73 incluse dans v4.6.0 (d14215e096cca46f9aa11f2201fac1c06ae7dc88),
  release publiée le2décembre11:24:40UTC ; rag3weaver passé en4.6.0 par
  89ed455687a0773f8295056fc7a82f4a67942baf/PR1133, ancêtre de origin/master vérifié.
- **Gravité** : un `revert_to` (donc une reprise après erreur ou mort) qui échoue, rarement, sous charge.
- **Atteignable en service** : oui, dans tout processus qui lance des sous-processus pendant qu'un index est ouvert
  (l'hôte de rag3weaver lance git, des outils, des agents).
- **Touche rag3weaver** : oui (`revert_to` du correctif du `commit_tagged` en erreur, et la garde d'ouverture).
- **Famille** : moteur
- **Pour** : lucivy
- **Signalé par** : recherche, dans la passe de lib entière de tty, sous forte charge (1er décembre 2026)

## Ce qu'on a vu

« shard_3: cannot create writer: Failed to acquire Lockfile: LockBusy … Failed to acquire index lock », une fois, au
`revert_to(g_base)` qui suit un `commit_tagged(g)` réussi. Rejoué seul : 0 sur 60 sous charge ; 200 rejeux à 20 de
front, chacun dans un processus qui ne lance aucun sous-processus : 0 sur 200.

## La cause

`LucivyHandle::reopen_writer_after` (lucivy_core/src/handle.rs), par lequel passent `revert_to`, les deltas et les
instantanés, détruisait l'écrivain du fragment (verrou rendu) puis en créait un autre (verrou repris). Le verrou est un
`flock` sur `.lucivy-writer.lock`, tenu par la **description** de fichier ouverte : un sous-processus lancé par un
autre fil pendant que l'écrivain vivait en garde une copie jusqu'à son `exec`. Si l'écrivain est détruit dans cette
fenêtre, le verrou reste tenu, et le nouvel écrivain reçoit `LockBusy`. Présent en 4.5.1.

## Le correctif

L'écrivain recréé hérite du verrou de l'ancien, comme `IndexWriter::rollback` le faisait déjà :
`IndexWriter::into_held_lock()` et `HeldWriterLock::reopen(&index)` (ld-lucivy). Aucun réessai, aucun délai. Seul
`reopen_writer_after` rendait puis reprenait ce verrou dans `lucivy_core`.

**Témoin déterministe** : `lucivy_core/tests/test_writer_keeps_its_lock.rs` (Linux) — le descripteur du verrou de
chaque fragment, trouvé dans `/proc/self/fd`, est dupliqué (la copie d'un enfant) et tenu pendant `revert_to(1)` :
rouge 3/3 avant, avec l'erreur exacte vue par rag3weaver ; vert 3/3 après.

## Clôture du 2 décembre après reprise

Ascendance de76b35bb dans tagv4.6.0 contrôlée dans lucivy, release GitHub
publiée vérifiée depuis luciepc. Dépendances lucivy-core et ld-lucivy4.6.0
relues sur origin/master rag3db et commit1133 ancêtre. Critères de clôture
remplis, sans nouveau rejeu ni nouvelle publication. Le défaut lazy_writer
à la réouverture est suivi séparément, pas couvert par cette clôture.
