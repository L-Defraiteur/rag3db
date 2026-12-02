// The join of the request in the graph (a selection names one entity; relations are traversed in the DAG): the shop's
// lines under the price whose EAN is the code of a product that passes the categories and the labels. Its input, from
// Collect: [the products selected, the lines selected], each hit's record under `data`.
let products = input[0];
let lines = input[1];
let codes = #{};
for p in products {
    let d = if "data" in p { p.data } else { p };
    codes[d.code] = true;
}
let out = [];
for r in lines {
    let d = if "data" in r { r.data } else { r };
    if d.ean in codes { out.push(d); }
}
out
