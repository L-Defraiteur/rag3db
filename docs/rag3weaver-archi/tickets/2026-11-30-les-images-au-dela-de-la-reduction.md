# Les images au-delà de la réduction : trois pistes différées

- **État** : ouvert, le 30 novembre 2026
- **Famille** : produit
- **Gravité** : basse aujourd'hui. Ce sont des formats et des volumes que la vision rencontrera en passant à l'échelle :
  une photo d'iPhone, une capture AVIF, un long document PDF.
- **Atteignable en service** : oui. Une image HEIC jointe à une demande est refusée en le disant.
- **Touche rag3weaver** : oui (`daemon_host/request_images.rs`, `templates/teammate/images.json`, et `burn_ppocr.rs`
  pour l'OCR)
- **Pour** : archi
- **Signalé par** : archi, à l'étude des bibliothèques d'images du 30 novembre 2026, validée par l'orchestrateur

## Le contexte

La réduction des images trop grandes avant l'envoi au modèle se fait avec `image` (MIT/Apache), déjà une dépendance
de l'OCR. Elle décode PNG, JPEG, WebP, BMP, GIF et TIFF en pur Rust. Trois besoins restent hors de ce lot, chacun
avec sa raison.

## Les trois pistes

1. **`fast_image_resize`** (MIT/Apache) : une réduction par SIMD, de 5 à 20 fois plus rapide que celle d'`image`, sur
   les mêmes tampons. Elle ne vaut la peine qu'en lots : l'embarquement multimodal, des milliers de pages. À ajouter le
   jour où ces lots existent, **après une mesure** du temps de réduction dans le lot.
2. **AVIF en lecture** : `image` le décode par `dav1d`, du C sous BSD-2 qui exige la bibliothèque système sur chaque
   poste. Un décodeur pur Rust, `rav1d` (BSD-2), mûrit. À reprendre quand une image AVIF arrive vraiment ; d'ici là,
   elle est refusée en le disant.
3. **PDF et grands documents** : rendre des pages en images, découpées en tuiles, pour la vision et pour l'OCR. La
   voie sous licence permise est `pdfium-render` (MIT/Apache), autour de PDFium (BSD-3 et Apache), dont le binaire
   doit être livré pour chaque plateforme. C'est un chantier à part.

**HEIC n'est pas une piste** : sa seule voie solide est `libheif`, sous LGPL, et nos licences sont Apache, MIT ou BSD
seulement. Une image HEIC est refusée avec « exporte en JPEG » (l'iPhone le propose).
