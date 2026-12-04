# ReadFileNode et pièces : témoin avant correction

Suite du [ticket existant](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md),
contrat ED dca5a00a0d et bibliothèque TTY22cc3a47958074c4258ba7af92e75b767cda5d1f.
Mandat : premier témoin ReadFileNode, pas de diff runtime partagé ni de déploiement.
C7 et TTY prévenus avant édition ; fichier de test autonome, aucun changement
code_tools.rs/code_nodes.rs/teammate_tools.rs.

Trois cas : texte normal, fixture XLSX de TTY copiée exactement, accès hors source
avec politique fermée. Le test appelle ReadFileNode::execute et une WorkingTree
autorisée ; seul le montage des fixtures écrit sur disque. Aucun détecteur n'est
reproduit dans ce témoin, aucune détection depuis texte lossy. Le cas XLSX demande
un refus du mode texte, pas le contenu d'un indice : l'action revient à ED selon
le catalogue réellement offert. La qualification XLSX de la fixture appartient
au pin TTY ; ce témoin ne prouve pas une nouvelle détection à l'exécution.

Frontière à recouper après rouge : FileSource::read ne fournit que String ;
WorkingTree transforme ses octets en UTF8 lossy avant le nœud. La bibliothèque
TTY probe_format attend Read+Seek sur octets autorisés. Aucune conversion inverse
String→octets ne reconstitue la source, aucun accès disque de secours à ajouter.
Sans capacité d'octets autorisés, le raccord de reconnaissance reste bloqué.
