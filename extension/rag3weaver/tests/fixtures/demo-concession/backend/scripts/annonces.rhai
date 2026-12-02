// The cleaned rows of the dealer's export as records of Annonce: the duplicates left out (NormalizeTableNode marks them),
// the price before tax already brought to the price with tax by the cleaning's rules, the energy kept as written — the
// true one is the related model's. The brand and the version as written kept beside; the key is made by scripts/cle.rhai.
let sheet = ();
for s in input.sheets {
    if s.name == "Stock VO" { sheet = s; }
}
let out = [];
for r in sheet.rows {
    if "duplicate_of" in r { continue; }
    out.push(#{
        ref: r["Réf"],
        marque: r["Marque"],
        marque_brute: r["Marque"],
        modele: r["Modèle"],
        version: r["Version"],
        version_brute: r["Version"],
        energie_ecrite: r["Énergie"],
        boite: `${r["BV"]}`.to_upper(),
        annee: `${r["Année/MEC"]}`,
        km: r["Km"],
        prix_ttc: r["Prix"],
    });
}
out
