// The book of the recipes that work: the first `count` of the ranking (the script frigo.rhai), as the data of the shipped
// template builtin:pdf/book.typ — a title, a subtitle, the theme's colours, and a chapter per recipe: what it lacks at
// its head, its ingredients, its steps. Its input: the ranking (`value`), the book's title, subtitle and theme, and
// the count of recipes it keeps.
let entries = [];
let n = 0;
for r in input.value {
    if n >= input.count { break; }
    n += 1;
    let lacks = if r.missing.is_empty() { "Il ne manque rien." } else {
        let names = r.missing.reduce(|s, m| if s == () { m } else { s + ", " + m });
        "Il te manque : " + names + "."
    };
    entries.push(#{
        title: r.title,
        subtitle: lacks,
        sections: [
            #{ heading: "Ingrédients", items: r.lines },
            #{ heading: "Préparation", items: r.steps, numbered: true }
        ]
    });
}
#{ title: input.titre, subtitle: input.sous_titre, language: "fr", theme: input.theme, entries: entries }
