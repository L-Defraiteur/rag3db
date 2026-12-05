# Le fichier de débordement d'une base garde des données de colonnes en clair, et survit à un arrêt brutal

- **État** : ouvert (5 décembre 2026, cœur c++)
- **Pour** : cœur c++
- **Famille** : moteur
- **Gravité** : faible aujourd'hui, où toute la base est en clair. Elle devient haute le jour où les bases d'un
  client sont chiffrées : ce fichier serait une copie en clair de ses données.
- **Atteignable en service** : oui. Une écriture qui dépasse le tampon déborde sur disque.
- **Touche rag3weaver** : oui, pour l'index hébergé de la ruche (les bases de ses clients).

## Ce que c'est

Relevé en écrivant la note de chiffrement (`docs/coeur-cpp/05-12-2026/01-note-chiffrement-d-une-base-par-cle.md`,
§2). Quand une écriture dépasse le tampon, le `Spiller` (`src/storage/buffer_manager/spiller.cpp`) écrit des
tampons de colonnes évincés dans `<base>.tmp`, par `FileHandle::writePagesToFile`, et les relit par
`FileInfo::readFromFile`. Ce sont les valeurs des lignes, telles quelles.

Le fichier est effacé à la construction du `Spiller` et à sa destruction (`removeFileIfExists`, lignes 23 et 64). Après
un arrêt brutal, il reste sur le disque jusqu'à la prochaine ouverture de la base. Il ne figure pas parmi les fichiers
qu'une copie ou une suppression de la base prend en compte, à vérifier (`getDatabaseFileSet` le cite ;
`.extensions` et `.wal.ecarte-*` non).

## Ce qui est attendu

- Le jour où les bases sont chiffrées : le `.tmp` passe par le même `FileInfo` chiffrant que la base (lot C3 de la
  note). Le témoin « aucun clair connu sur le disque » force un débordement.
- D'ici là : rien n'est à corriger pour la confidentialité. Un témoin peut toutefois dire qu'un arrêt brutal pendant
  un débordement laisse un `.tmp` que la réouverture efface.
