// Exercise the exact function embedded in the agent-scripted page, no stock/oracle supplied to it.
const fs=require('node:fs'),vm=require('node:vm'),assert=require('node:assert/strict');
const src=fs.readFileSync(process.argv[2],'utf8');const fn=src.split('function searchRows(value){')[1].split('\nasync function search()')[0];
const parse=vm.runInNewContext('(function searchRows(value){'+fn+')');
const receipt=JSON.parse(fs.readFileSync(process.argv[3],'utf8'));
const input=JSON.parse(receipt.audit[0].text);const before=JSON.stringify(input);const rows=parse(input);
assert(Array.isArray(rows));assert.equal(rows.length,input.length);assert.equal(JSON.stringify(rows),before);assert.equal(JSON.stringify(input),before);
assert.throws(()=>parse(receipt.audit[0].text));
assert.throws(()=>parse({result:input}));
const missing=JSON.parse(before);delete missing[0].data.ref;assert.throws(()=>parse(missing));
assert.throws(()=>parse([input[0],input[0]]));
assert.throws(()=>parse([{data:{ref:''}}]));
assert.deepEqual(JSON.parse(JSON.stringify(parse([]))),[]);
console.log(JSON.stringify({checks:8,passed:8,actual_receipt:true,first_ref:rows[0].data.ref,records:rows.length,source_unmodified:true,markdown_not_decoded_here:true}));
