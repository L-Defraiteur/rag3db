// The key of a vehicle version, made the same way on both sides of the relation annonce_de: the brand in its ADEME form
// (the declared table tables/marques.json), then brand, model and version in capitals, their spaces reduced, a year
// copied at the end of the version taken out, joined by « | ». Its input: the records (`value`), the brands' table
// (`marques`) and the field to write (`champ`: cle for a Modele, cle_modele for an Annonce).
fn part(text) {
    let t = `${text}`.to_upper();
    let words = t.split(" ").filter(|w| w != "");
    words.reduce(|s, w| if s == () { w } else { s + " " + w })
}
let out = [];
for r in input.value {
    let brand = if r.marque in input.marques { input.marques[r.marque] } else { r.marque };
    let version = regex_replace(`${r.version}`, "\\s+(19|20)\\d\\d\\s*$", "");
    r[input.champ] = part(brand) + "|" + part(r.modele) + "|" + part(version);
    r.marque = brand;
    r.version = version;
    out.push(r);
}
out
