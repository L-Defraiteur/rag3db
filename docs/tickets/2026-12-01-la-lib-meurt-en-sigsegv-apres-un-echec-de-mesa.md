# La lib meurt en SIGSEGV après un échec d'allocation de Mesa, à la passe du pousseur

- **État** : ouvert (1er décembre 2026, écrit par G à la demande de c7)
- **Pour** : à attribuer
- **Famille** : moteur
- **Gravité** : un lot vert rendu rouge sans assertion. Vu une fois, le 1er décembre 2026 à 09 h 10.
- **Atteignable en service** : inconnu
- **Touche rag3weaver** : à départager

Ce qui est en cause n'est pas encore départagé : l'outillage des passes du pousseur (l'environnement de son unité),
ou les embarqueurs et l'OCR sur le GPU (`burn-embedder`, `burn-ocr`) qui ouvrent un contexte Mesa.

## Ce qui s'est passé

La passe lib du lot `file-access-boundary` (tête reposée 935d84ac73 sur master fdcb73baa1, lib fc64aca6f3, features des
passes) est morte au milieu des tests :

```
MESA-EGL: warning: DRI2: failed to create screen
MESA-EGL: warning: MESA-LOADER: failed to retrieve device information
MESA-EGL: warning: egl: failed to create dri2 screen
MESA: error: Failed to create anonymous file for memory allocations
error: test failed, to rerun pass `--lib`
Caused by:
  process didn't exit successfully: `…/target-pusher/debug/deps/rag3weaver-f95f11331168a6fa` (signal: 11, SIGSEGV: invalid memory reference)
```

- 22 lignes `MESA-EGL` juste avant la mort ; 3 217 tests verts ; les six « FAILED » du journal sont ceux qui étaient en vol
  (`daemon_host::worktrees` ×4, `physical_index::native_applied_journal…`, `chemin_d_ecriture_tests::les_aretes…`),
  sans message d'assertion.
- La passe avait son TMPDIR en mémoire vive (`/dev/shm/r3w-passe-noyVMh`, 72 Gio disponibles au départ), un pic mémoire de
  12,6 Gio ; à 09 h 2x, `/dev/shm` est à 9 % et le disque `/` à 91 %.
- « Failed to create anonymous file » : Mesa crée ses fichiers anonymes par `memfd_create` ou sous `XDG_RUNTIME_DIR`
  ou `/tmp` ; l'échec dit qu'il n'a pas pu, et le SIGSEGV suit l'usage d'une allocation ratée.
- Le même lot, joué deux fois de bout en bout par son auteur sur sa base (lib entière, mêmes features), était vert ;
  le rejeu sur la tête reposée est à faire (voir « Ce qu'il faut »).

Journal : `~/.cache/rag3weaver-build/pusher-20261201-085645-686-file-access-boundary/lib.log` (et `resume.log`), à
luciepc.

## Ce qu'il faut

1. Savoir quel test ouvre un contexte EGL ou wgpu dans la lib (les embarqueurs `burn`, l'OCR), et s'il le fait sans
   `poste gpu`.
2. Savoir pourquoi Mesa n'a pas pu créer son fichier anonyme à ce moment (descripteurs, `memfd` refusé, `XDG_RUNTIME_DIR`
   absent sous l'unité du pousseur, mémoire verrouillée).
3. Que la passe dise un tel arrêt comme un arrêt de la machine (signal, sans assertion), pas comme six rouges de code.
