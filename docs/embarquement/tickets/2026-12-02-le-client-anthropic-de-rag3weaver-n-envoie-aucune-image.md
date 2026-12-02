# Le client Anthropic de rag3weaver n'envoie aucune image

- **État** : ouvert (2 décembre 2026, embarquement ; relevé en écrivant le témoin d'aller-retour du lot 2 de nect4r, le
  format Anthropic entrant)
- **Pour** : qui tient `anthropic_llm.rs` ; embarquement peut le prendre
- **Famille** : produit
- **Gravité** : moyenne. Une image d'un tour utilisateur disparaît sans avertissement quand le modèle est un Claude
  appelé par `AnthropicLlm` ; le modèle répond sans l'avoir vue, et l'appelant croit qu'il l'a vue.
- **Atteignable en service** : oui, dès qu'un tour porte des images (`Turn::images`) et que la source de modèle est
  Anthropic. Le client compatible OpenAI, lui, les envoie à un modèle déclaré `vision` (`OpenAiLlm::with_vision`).
- **Touche rag3weaver** : oui, `src/anthropic_llm.rs` (l'écriture des tours en blocs, autour de `request_body`)

## Ce que c'est

Témoin joué le 2 décembre à luciepc (nect4r, branche `lot-2-anthropic-wire`, rag3weaver au rev `b045e7a11e`) : le
corps exact que le client Python `anthropic` 2.16.0 envoie pour une image en base64 suivie d'un texte, lu en `Turn`
(le texte, et l'image dans `Turn::images`), puis réécrit par `AnthropicLlm::new(…).without_thinking().request_body` :
le message utilisateur ne porte plus que le bloc `text` ; le bloc `image` (`source: {type: "base64", media_type,
data}`) n'est pas écrit. Le même tour réécrit par `OpenAiLlm::with_vision(true)` porte bien son image
(`image_url: {url: "data:image/png;base64,…"}`).

Sur master du 2 décembre, `anthropic_llm.rs` ne lit toujours pas `Turn::images` (aucune occurrence de `images` ni de
`"image"`).

## Ce qui reste à faire

1. Un témoin rouge dans `anthropic_llm.rs` : un tour utilisateur avec une image donne un bloc `image` en base64, avant
   le texte, comme le fait le client officiel.
2. L'écrire, et décider s'il faut un réglage `vision` comme chez `OpenAiLlm` (un Claude récent voit les images ; un
   modèle qui ne les voit pas doit-il les recevoir quand même ?).
3. Dans nect4r, le témoin d'aller-retour Anthropic (`tests/anthropic_wire.rs`) compare l'image elle aussi une fois
   ce ticket fermé ; aujourd'hui il la vérifie par l'amont compatible OpenAI et la laisse de côté pour l'amont
   Anthropic, en citant ce ticket.
