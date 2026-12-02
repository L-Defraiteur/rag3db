// The sheet `salissures` of the export (the node's input, the whole document) as a map: each kind's stable key and the lines it touched — the truth the
// cleaning's report is judged against.
let truth = #{};
for s in input.sheets {
    if s.name == "salissures" {
        for r in s.rows { truth[r["clé"]] = r["lignes touchées"]; }
    }
}
truth
