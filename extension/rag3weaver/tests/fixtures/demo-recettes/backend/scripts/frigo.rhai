// « Voilà ce que j'ai chez moi » → the recipes that work, by the fridges' rules of the demos (the contract of
// demo-data/README.md, held by test_recipes_fridges.py; written here again, independently, and judged on the same
// answers). A term is normalised: lower case, « œ » → « oe », accents taken off, everything but the letters a to z a
// space, then each word made singular (a final « s » or « x » after at least three letters) unless the table keeps its
// plural. A recipe's line is read against the vocabulary (the synonyms' table, the cupboard, the fridge), the longest
// expression first, up to five words; the words read are not read again. Two ingredients are the same when the table
// gives them the same Open Food Facts category, else the same form; one name per identity, the first term read. Missing:
// the identities absent from the fridge and the cupboard, plus each line where nothing is read, under its text between
// « ». Kept with at least 3 ingredients (unknown lines included) and at least 2 used; ranked by missing ascending, used
// descending, title ascending. Its input: the recipes (`value`), the fridge, the cupboard and the synonyms' table.
fn fold(text) {
    let t = `${text}`.to_lower();
    for pair in [["œ", "oe"], ["æ", "ae"], ["à", "a"], ["â", "a"], ["ä", "a"], ["á", "a"], ["é", "e"], ["è", "e"], ["ê", "e"], ["ë", "e"],
                 ["î", "i"], ["ï", "i"], ["í", "i"], ["ô", "o"], ["ö", "o"], ["ó", "o"], ["ù", "u"], ["û", "u"], ["ü", "u"], ["ú", "u"], ["ç", "c"], ["ñ", "n"]] {
        t.replace(pair[0], pair[1]);
    }
    regex_replace(t, "[^a-z]+", " ")
}
fn normalise(text, keep) {
    let words = fold(text).split(" ").filter(|w| w != "");
    let out = "";
    for w in words {
        let s = if !keep.contains(w) && w.len() >= 4 && (w.ends_with("s") || w.ends_with("x")) { w.sub_string(0, w.len() - 1) } else { w };
        out = if out == "" { s } else { out + " " + s };
    }
    out
}
let keep = [];
// (`trim` changes its string in place and gives nothing: a trimmed copy is made first.)
for w in input.synonymes.keep_plural ?? [] { let k = fold(w); k.trim(); keep.push(k); }
// The synonyms' table: each normalised term → [head form, category]; the first entry that gives a term keeps it.
let table = #{};
for e in input.synonymes.entries {
    let head = normalise(e.fr[0], keep);
    for term in e.fr + (e.en ?? []) {
        let t = normalise(term, keep);
        if !(t in table) { table[t] = [head, e.off_category]; }
    }
}
fn identity(table, t) { if t in table { table[t][1] } else { t } }
let have = input.frigo.items.map(|x| identity(table, normalise(x, keep)));
let pantry = input.placard.items.map(|x| identity(table, normalise(x, keep)));
let vocabulary = #{};
for t in table.keys() { vocabulary[t] = true; }
for x in input.placard.items { vocabulary[normalise(x, keep)] = true; }
for x in input.frigo.items { vocabulary[normalise(x, keep)] = true; }
fn read_line(line, vocabulary) {
    let words = line.split(" ").filter(|w| w != "");
    let found = [];
    let i = 0;
    while i < words.len() {
        let hit = false;
        let top = if words.len() - i < 5 { words.len() - i } else { 5 };
        for k in 0..top {
            let n = top - k;
            let phrase = "";
            for j in 0..n { phrase = if phrase == "" { words[i + j] } else { phrase + " " + words[i + j] }; }
            if phrase in vocabulary {
                if !found.contains(phrase) { found.push(phrase); }
                i += n;
                hit = true;
                break;
            }
        }
        if !hit { i += 1; }
    }
    found
}
let out = [];
for r in input.value {
    let known = [];
    let unknown = [];
    for line in r.ingredient_lines {
        let found = read_line(normalise(line, keep), vocabulary);
        for t in found { if !known.contains(t) { known.push(t); } }
        if found.is_empty() { let shown = `${line}`; shown.trim(); unknown.push(shown); }
    }
    known.sort();
    let names = #{};
    let order = [];
    for t in known {
        let id = identity(table, t);
        if !(id in names) { names[id] = t; order.push(id); }
    }
    if order.len() + unknown.len() < 3 { continue; }
    let used = [];
    let missing = [];
    for id in order {
        if have.contains(id) { used.push(names[id]); } else if !pantry.contains(id) { missing.push(names[id]); }
    }
    used.sort();
    missing.sort();
    for l in unknown { missing.push("« " + l + " »"); }
    if used.len() >= 2 { out.push(#{ title: r.title, used: used, missing: missing, lines: r.ingredient_lines, steps: r.steps }); }
}
out.sort(|a, b| if a.missing.len() != b.missing.len() { a.missing.len() - b.missing.len() } else if a.used.len() != b.used.len() { b.used.len() - a.used.len() } else if a.title < b.title { -1 } else if a.title > b.title { 1 } else { 0 });
out
