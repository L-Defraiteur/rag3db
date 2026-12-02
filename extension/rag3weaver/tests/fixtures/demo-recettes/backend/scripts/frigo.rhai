// « Voilà ce que j'ai chez moi » → the recipes that work, by the fridges' rules (embarquement, 2 December 2026):
// a term is folded (lower case, « œ » → « oe », accents taken off, spaces reduced), each of its words made singular (a
// final « s » or « x » after at least three letters), then the synonyms' table gives the head form of its entry and its
// Open Food Facts category. A line of a recipe is read against the vocabulary (the table's forms, the fridge, the
// cupboard and the declared vocabulary), the longest expression first: « pomme de terre » is read, and its words serve
// no more for « pomme ». A fridge's item covers an ingredient when their categories are equal, if both have one, else
// when their forms are equal. The cupboard is never missing. Ranked by missing ascending, used descending, title
// ascending; kept with at least 3 ingredients read and at least 2 used. Its input: the recipes (`value`), the fridge,
// the cupboard, the declared vocabulary and the synonyms' table.
fn fold(text) {
    let t = `${text}`.to_lower();
    for pair in [["œ", "oe"], ["æ", "ae"], ["à", "a"], ["â", "a"], ["ä", "a"], ["é", "e"], ["è", "e"], ["ê", "e"], ["ë", "e"],
                 ["î", "i"], ["ï", "i"], ["ô", "o"], ["ö", "o"], ["ù", "u"], ["û", "u"], ["ü", "u"], ["ç", "c"], ["’", "'"]] {
        t.replace(pair[0], pair[1]);
    }
    let words = t.split(" ").filter(|w| w != "");
    words
}
fn singular(words) {
    words.map(|w| if w.len() >= 4 && (w.ends_with("s") || w.ends_with("x")) { w.sub_string(0, w.len() - 1) } else { w })
}
fn form(text) {
    let words = singular(fold(text));
    words.reduce(|s, w| if s == () { w } else { s + " " + w })
}
// The synonyms' table: each form of an entry → [head form, category].
let table = #{};
for e in input.synonymes.entries {
    let head = form(e.fr[0]);
    for f in e.fr { table[form(f)] = [head, e.off_category]; }
}
fn known(table, f) { if f in table { table[f] } else { [f, ()] } }
let pantry = input.placard.items.map(|x| known(table, form(x))[0]);
let fridge = input.frigo.items.map(|x| known(table, form(x)));
// The vocabulary, longest first (by its count of words, then its length).
let vocabulary = [];
for f in table.keys() { vocabulary.push(f); }
for x in input.frigo.items { vocabulary.push(form(x)); }
for x in input.placard.items { vocabulary.push(form(x)); }
for x in input.vocabulaire.items { vocabulary.push(form(x)); }
vocabulary.sort(|a, b| { let wa = a.split(" ").len(); let wb = b.split(" ").len(); if wa != wb { wb - wa } else { b.len() - a.len() } });
fn read_line(line, vocabulary) {
    let words = singular(fold(line));
    let found = [];
    let used = [];
    for i in 0..words.len() { used.push(false); }
    for v in vocabulary {
        let vw = v.split(" ");
        let n = vw.len();
        if n > words.len() { continue; }
        for i in 0..=(words.len() - n) {
            let hit = true;
            for j in 0..n { if used[i + j] || words[i + j] != vw[j] { hit = false; break; } }
            if hit {
                for j in 0..n { used[i + j] = true; }
                if !found.contains(v) { found.push(v); }
            }
        }
    }
    found
}
let out = [];
for r in input.value {
    let read = [];
    for line in r.ingredient_lines {
        for f in read_line(line, vocabulary) {
            let k = known(table, f);
            if !read.some(|x| x[0] == k[0]) { read.push(k); }
        }
    }
    let used = 0;
    let missing = [];
    for k in read {
        if pantry.contains(k[0]) { continue; }
        let covered = fridge.some(|f| if k[1] != () && f[1] != () { f[1] == k[1] } else { f[0] == k[0] });
        if covered { used += 1; } else { missing.push(k[0]); }
    }
    missing.sort();
    if read.len() >= 3 && used >= 2 {
        out.push(#{ title: r.title, missing: missing, used: used, lines: r.ingredient_lines, steps: r.steps });
    }
}
out.sort(|a, b| if a.missing.len() != b.missing.len() { a.missing.len() - b.missing.len() } else if a.used != b.used { b.used - a.used } else if a.title < b.title { -1 } else if a.title > b.title { 1 } else { 0 });
out
