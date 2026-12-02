// The cleaned rows of the shop's export as records of Releve: the duplicates left out (NormalizeTableNode marks them,
// it never removes them), the quantity copied into a name taken out, the abbreviated aisles named by the declared table
// tables/rayons.json; the designation and the aisle as written kept beside. The EAN stays text, 8 or 13 digits.
let sheet = ();
for s in input.value.sheets {
    if s.name == "Rayons Magasin Centre" { sheet = s; }
}
let rayons = input.rayons;
let out = [];
for r in sheet.rows {
    if "duplicate_of" in r { continue; }
    let written = r["Désignation"];
    let name = regex_replace(written, "\\s+\\d+([,.]\\d+)?\\s*(G|KG|ML|CL|L)\\b.*$", "");
    let aisle = r["Rayon"];
    let named = if aisle in rayons { rayons[aisle] } else { aisle };
    out.push(#{
        ean: `${r["EAN"]}`,
        designation: name,
        designation_brute: written,
        marque: r["Marque"],
        rayon: named,
        rayon_brut: aisle,
        contenance: r["Contenance"],
        prix_ttc: r["Prix TTC"],
        date: `${r["Dernier relevé"]}`,
    });
}
out
