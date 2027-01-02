import test from "node:test";
import assert from "node:assert/strict";
import { assertTargetLanguage, buildAtomicInsertSql, requestMlxTranslation, sourceSnapshot, sourceSnapshotHash } from "./translate-memes-mlx-linked.mjs";
import { validateIntakePack } from "./translation-intake.mjs";

const source = {
  id:"00000000-0000-0000-0000-000000000001", short_id:"abcdefgh", slug:"synthetic-meme",
  title:"테스트 밈", summary:"원문 요약", description:"원문 설명", origin:"원문 유래",
  usage_note:null, caution:null, aliases:["테스트 밈"], usage_examples:[],
  updated_at:"2026-08-08T00:00:00.000Z",
};
const clean = {
  title:"An English meme", summary:"A playful reaction.", description:"A concise cultural explanation.",
  origin:"The exact origin is uncertain.", usage_note:null, caution:null,
  aliases:["Cafe\u0301 meme","2026","Park Mi-kyung"], usage_examples:[],
};
const validEx = {...clean,usage_note:"Use among friends.",caution:"Avoid formal settings.",
  usage_examples:[{situation:"Chat",text:"That was impressive."}]};
const variants = [
  ["title",{title:"Totally Turned the Stage Upside Down (무대를 뒤집어 놓으셨다)"}],
  ["summary",{summary:"A playful reaction (테스트 밈)."}],
  ["description",{description:"A concise cultural explanation. 한"}],
  ["origin",{origin:"An uncertain origin. ㅎ"}],
  ["usage_note",{usage_note:"Use among friends. ﾡ"}],
  ["caution",{caution:"Avoid formal settings. 韓"}],
  ["usage_examples[0].situation",{usage_examples:[{situation:"Chat カナ",text:"That was impressive."}]}],
  ["usage_examples[0].text",{usage_examples:[{situation:"Chat",text:"That was impressive. Русский"}]}],
  ["aliases[0]",{aliases:["테스트 밈"]}],
  ["aliases[0]",{aliases:["English alias (日本語)"]}],
  ["aliases[0]",{aliases:["English alias (العربية)"]}],
  ["title shared-script letter",{title:"English meme ー"}],
  ["caution shared-script letter",{caution:"Avoid formal speech ـ"}],
  ["description source-script mark",{description:"A concise explanation. ゙"}],
  ["aliases duplicate",{aliases:["Same-term","same term"]}],
];
test("accepts English-only script eligibility with Latin names and unchanged source evidence",()=>{
  const before=JSON.stringify(source);
  assert.equal(assertTargetLanguage(clean,"en",source),clean);
  assert.equal(assertTargetLanguage(validEx,"en",source),validEx);
  assert.equal(JSON.stringify(source),before);
  assert.equal(assertTargetLanguage({...clean,title:"Cafe\u0301 and Beyoncé",aliases:["8282","OʼConnor"],description:"An English meme 1️⃣."},"en").aliases[0],"8282");
});
for(const [field,override] of variants) {
  test("rejects mixed or malformed EN "+field+" "+JSON.stringify(override),()=>{
    assert.throws(()=>assertTargetLanguage({...validEx,...override},"en",source),/not valid en text|aliases/);
  });
}
for(const [title,alias] of [
  ["An English meme","an-english-meme"],
  ["An English meme","AN English Meme"],
  ["An English meme","\u0301"],
  ["An English meme","\u200D"],
  ["Café meme","Cafe\u0301-meme"],
]) {
  test("EN alias rejects title duplicate or non-lexical key "+JSON.stringify([title,alias]),()=>{
    assert.throws(()=>assertTargetLanguage({...clean,title,aliases:[alias]},"en"),/aliases/);
  });
}
test("EN alias lexical eligibility preserves numeric and accented Latin entries",()=>{
  const translation={...clean,aliases:["8282","Cafe\u0301 reaction","O’Connor"]};
  assert.equal(assertTargetLanguage(translation,"en"),translation);
});
test("EN accepts documented Hawaiian okina inside Latin proper names",()=>{
  const translation={...clean,title:"Hawaiʻi meme",aliases:["Hawaiʻi reaction","Oʻahu story"]};
  assert.equal(assertTargetLanguage(translation,"en"),translation);
});
test("non-English locale title and alias exception remains unchanged",()=>{
  const ja={title:"テスト（테스트）",summary:"テストの説明です。",description:"日本語の説明です。",origin:"起源は不明です。",usage_note:null,caution:null,aliases:["테스트"],usage_examples:[]};
  assert.equal(assertTargetLanguage(ja,"ja",source),ja);
});
test("intake rejects mixed title/alias and keeps exact source snapshot",()=>{
  const hash=sourceSnapshotHash(sourceSnapshot(source));
  function report(translation){return validateIntakePack({pack:{rows:[{locale:"en",meme:source,source_snapshot_hash:hash,translation}]},worklist:{total:1,byMemeId:new Map([[source.id,source.short_id]])}});}
  assert.equal(report(clean).ok,true);
  for(const override of [{title:"An English meme (테스트 밈)"}, {aliases:["테스트 밈"]}, {aliases:["an-english-meme"]}, {aliases:["\u0301"]}, {aliases:["\u200D"]}]) {
    const bad=report({...clean,...override});assert.equal(bad.ok,false);assert.match(bad.errors.join("\n"),/not valid en text|aliases/);
  }
  assert.equal(sourceSnapshotHash(sourceSnapshot(source)),hash);
});
test("direct EN SQL artifact builder rejects mixed text and unexpected overlay fields",()=>{
  const arg={meme:source,locale:"en",translation:clean,model:"synthetic"};
  assert.match(buildAtomicInsertSql(arg),/source_snapshot_hash/);
  assert.throws(()=>buildAtomicInsertSql({...arg,translation:{...clean,title:"Test (테스트 밈)"}}),/not valid en text/);
  assert.throws(()=>buildAtomicInsertSql({...arg,translation:{...clean,source_title:"forged"}}),/exact schema/);
  assert.throws(()=>buildAtomicInsertSql({...arg,translation:{...clean,localized_slug:"테스트"}}),/exact schema/);
  for(const aliases of [["an-english-meme"],["\u0301"],["\u200D"]]) assert.throws(()=>buildAtomicInsertSql({...arg,translation:{...clean,aliases}}),/aliases/);
});
test("EN prompt directs every visible field English-only and retries bilingual model output; no real network",async()=>{
  const requests=[];
  const result=await requestMlxTranslation({locale:"en",meme:source,endpoint:"http://synthetic.invalid",model:"fixture",
    fetchImpl:async(_url,init)=>{
      const payload=JSON.parse(init.body);requests.push(payload);
      return {ok:true,async json(){return {choices:[{finish_reason:"stop",message:{content:JSON.stringify({...clean,usage_note:"",caution:"",...(requests.length===1?{title:"Test (테스트 밈)"}:{})})}}]}}};
    }});
  assert.equal(result.title,clean.title);assert.equal(requests.length,2);
  const prompt=requests[0].messages[0].content;
  assert.match(prompt,/every visible field/i);
  assert.match(prompt,/never include raw original-language/i);
  assert.doesNotMatch(prompt,/Hangul is permitted only as the original meme name/);
  assert.match(requests[1].messages[1].content,/title is not valid en text/);
});
