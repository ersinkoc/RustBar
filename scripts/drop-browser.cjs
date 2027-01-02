// Mobile layout smoke test. All requests go through a TLS client that
// trusts only the short-lived fixture certificate sent on stdin.
const {chromium,devices} = require("playwright-core");
const {X509Certificate} = require("node:crypto");
const https = require("node:https");
const fs = require("node:fs");
const assert = require("node:assert/strict");
async function run(){
 const {url,der,device} = JSON.parse(fs.readFileSync(0,"utf8"));
 const ca = new X509Certificate(Buffer.from(der)).toString();
 const origin = new URL(url).origin;
 assert.equal(new URL(url).hostname,"127.0.0.1");
 const browser = await chromium.launch({channel:"msedge",headless:true});
 try {
  const page = await browser.newPage({...devices[device],acceptDownloads:true});
  page.setDefaultTimeout(7500);
  await page.route("**/*",async route=>{
    const r=route.request(),u=new URL(r.url());
    if(u.origin!==origin) return route.abort();
    const data=r.postDataBuffer();
    const headers=await r.allHeaders();
    delete headers.connection;
    if(r.method()==="POST")headers["content-length"]=String(data?.length??0);
    const result=await new Promise((resolve,reject)=>{
      const req=https.request(u,{method:r.method(),ca,headers,agent:false,timeout:6000},res=>{
        const parts=[];
        res.on("data",p=>parts.push(p));
        res.on("end",()=>resolve({status:res.statusCode,headers:res.headers,body:Buffer.concat(parts)}));
      });
      req.on("error",reject);
      req.end(data||undefined);
    });
    await route.fulfill(result);
  });
  await page.goto(url);
  await page.click("#join");
  await page.waitForSelector("#connected");
  assert.match(await page.textContent("#code"),/^\d{6}$/);
  assert.equal(await page.evaluate(()=>location.hash),"");
  await page.fill("#draft","Mobile link test");
  await page.click("#send");
  await page.setInputFiles("#pick",[{name:"first.txt",mimeType:"text/plain",buffer:Buffer.from("one")},{name:"second.txt",mimeType:"text/plain",buffer:Buffer.from("two")}]);
  await page.waitForFunction(()=>document.querySelectorAll("#queue progress[value='1']").length===2);
  await page.waitForFunction(()=>document.querySelector("#message").textContent==="Desktop link test");
  const download=page.waitForEvent("download");
  await page.click("#files button");
  const file=await download;
  assert.equal(file.suggestedFilename(),"out.txt");
  assert.equal(fs.readFileSync(await file.path(),"utf8"),"from desktop");
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
  await page.click("#stop");
  await page.waitForSelector("#connected",{state:"hidden"});
  console.log(device+" layout passed");
 }finally{await browser.close()}
}
run().catch(e=>{console.error(e.name, e.stack.split("\n").filter(l=>l.includes("drop-browser.cjs")).at(-1));process.exitCode=1;});
