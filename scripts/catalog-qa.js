'use strict';
const fs=require('fs');const os=require('os');const path=require('path');const assert=require('assert');
const ExcelJS=require('exceljs');
const {CatalogStore,inferGoogle}=require('../src/catalog-store');
const {parseSourceBuffer,ACCEPTED_EXTENSIONS}=require('../src/ingest');
const root=path.resolve(__dirname,'..'),fixtures=path.join(__dirname,'fixtures');
const checks=[];
function check(name,fn){try{fn();checks.push({name,ok:true})}catch(e){checks.push({name,ok:false,error:e.message});throw e}}
function fixture(name){return fs.readFileSync(path.join(fixtures,name))}
async function waitFor(predicate,{timeout=7000,interval=100}={}){const deadline=Date.now()+timeout;while(Date.now()<deadline){if(predicate())return true;await new Promise(r=>setTimeout(r,interval))}return !!predicate()}
(async()=>{
 const mv=JSON.parse(fs.readFileSync(path.join(root,'catalog/catalogs/mob-variety.json'),'utf8'));
 const mg=JSON.parse(fs.readFileSync(path.join(root,'catalog/catalogs/mob-girl.json'),'utf8'));
 check('Mob Variety exact count',()=>assert.equal(mv.items.length,293));
 check('Mob Variety collections',()=>assert.equal(mv.build.collections,19));
 check('Mob Variety ships no static embedded media',()=>{assert.equal(Object.keys(mv.assets).length,0);assert(mv.items.every(x=>!x.iconAsset&&!x.authorAsset&&!x.galleryAsset))});
 check('Mob Variety live media source coverage',()=>assert(mv.items.every(x=>/^https?:\/\//.test(x.primaryUrl||''))));
 check('Mob Girl exact count',()=>assert.equal(mg.items.length,312));
 check('Mob Girl ranks 1..312',()=>{assert.equal(mg.items[0].rank,1);assert.equal(mg.items.at(-1).rank,312)});
 check('Mob Girl scores absent',()=>assert(mg.items.every(x=>x.overallScore===null||x.overallScore===undefined||x.overallScore==='')));
 check('Unique stable IDs',()=>{for(const x of [mv,mg])assert.equal(new Set(x.items.map(i=>i.id)).size,x.items.length)});
 check('Exact HTTP primary links',()=>{for(const x of [mv,mg])assert(x.items.every(i=>/^https?:\/\//.test(i.primaryUrl||'')))});
 check('Google URL inference',()=>{const x=inferGoogle('https://docs.google.com/spreadsheets/d/abc_DEF-123/edit');assert.equal(x.format,'xlsx');assert.equal(x.id,'abc_DEF-123')});
 check('JetSetCraft Google URL inference',()=>{const x=inferGoogle('https://docs.google.com/spreadsheets/d/1XMz9w0BZexT9WhU66WmGQeaBsbPxuPYoqkZ3L0AVf68/edit?gid=349919569#gid=349919569');assert.equal(x.id,'1XMz9w0BZexT9WhU66WmGQeaBsbPxuPYoqkZ3L0AVf68');assert.equal(x.exportUrl,'https://docs.google.com/spreadsheets/d/1XMz9w0BZexT9WhU66WmGQeaBsbPxuPYoqkZ3L0AVf68/export?format=xlsx')});
 check('Declared ingest extensions',()=>{for(const ext of ['.xlsx','.xlsm','.csv','.tsv','.json','.docx','.pdf','.md','.markdown','.txt','.html','.htm','.zip'])assert(ACCEPTED_EXTENSIONS.has(ext),ext)});
 const tinyXlsx=parseSourceBuffer(fixture('tiny-catalog.xlsx'),{filePath:'tiny-catalog.xlsx'});
 check('XLSX ingest fixture',()=>{assert.equal(tinyXlsx.items.length,2);assert.equal(tinyXlsx.items[0].rank,1);assert.equal(tinyXlsx.items[0].overallScore,9.5);assert.equal(tinyXlsx.items[1].primaryUrl,'https://example.com/beta')});
 const atlasBook=new ExcelJS.Workbook(),atlasMaster=atlasBook.addWorksheet('01 Master Rankings'),atlasDashboard=atlasBook.addWorksheet('00 Dashboard'),atlasScour=atlasBook.addWorksheet('15 Scour Additions');
 const atlasHeaders=['Overall Rank','Category Rank','Tier','Name','Research Type','Category','Subcategory','Edition / Platform','Loader / Runtime','Version / Era','Creator / Team','Primary Link','Source / Repo','Freshness / Status','Mechanics / Assets Worth Studying','JetSetCraft Opportunity / Why It Matters','Overall Score'];
 atlasMaster.addRow(['Atlas']);atlasMaster.addRow(['Two unique references']);atlasMaster.addRow([]);atlasMaster.addRow(atlasHeaders);
 atlasMaster.addRow([1,1,'S','Atlas Alpha','Mod reference','Movement','Grinding','Java','Fabric','1.20.1','Alpha Team','https://modrinth.com/mod/atlas-alpha','https://github.com/example/atlas-alpha','Active','Grinding mechanics','Direct production fit',9.8]);
 atlasMaster.addRow([2,1,'A','Atlas Beta','Tool','Assets','Models','All','Desktop','Current','Beta Team','https://example.com/atlas-beta','https://example.com/atlas-beta/docs','Current','Model pipeline','Asset workflow',8.4]);
 atlasDashboard.addRow(atlasHeaders);atlasDashboard.addRow([1,1,'S','Atlas Alpha','Mod reference','Movement','Grinding','Java','Fabric','1.20.1','Alpha Team','https://modrinth.com/mod/atlas-alpha','https://github.com/example/atlas-alpha','Active','Grinding mechanics','Direct production fit',9.8]);
 atlasScour.addRow(atlasHeaders);atlasScour.addRow(atlasHeaders.map((header,index)=>index===3?'Reference':header));atlasScour.addRow([2,1,'A','Atlas Beta','Tool','Assets','Models','All','Desktop','Current','Beta Team','https://example.com/atlas-beta','https://example.com/atlas-beta/docs','Current','Model pipeline','Asset workflow',8.4]);
 const atlasParsed=parseSourceBuffer(Buffer.from(await atlasBook.xlsx.writeBuffer()),{filePath:'atlas.xlsx'});
 check('Multi-sheet research atlas fidelity',()=>{assert.equal(atlasParsed.meta.primarySheet,'01 Master Rankings');assert.equal(atlasParsed.items.length,2);assert.equal(atlasParsed.items[0].rank,1);assert.equal(atlasParsed.items[0].primaryCategory,'Movement');assert.equal(atlasParsed.items[0].loader,'Fabric');assert.equal(atlasParsed.items[0].minecraftVersions,'1.20.1');assert.equal(atlasParsed.items[0].githubUrl,'https://github.com/example/atlas-alpha');assert.equal(atlasParsed.items[0].overallScore,9.8);assert(atlasParsed.items[0].collections.includes('00 Dashboard'));assert(!atlasParsed.items.some(item=>item.name==='Reference'))});
 const tinyDoc=parseSourceBuffer(fixture('tiny-guide.docx'),{filePath:'tiny-guide.docx'});
 check('DOCX narrative ingest fixture',()=>{assert.equal(tinyDoc.documents.length,1);assert(tinyDoc.documents[0].text.includes('Narrative context'))});
 const tinyPdf=parseSourceBuffer(fixture('tiny-guide.pdf'),{filePath:'tiny-guide.pdf'});
 check('PDF fixed narrative ingest fixture',()=>{assert.equal(tinyPdf.meta.pageCount,1);assert.equal(tinyPdf.meta.textExtractionMode,'lightweight-best-effort');assert(tinyPdf.documents[0].text.includes('Fixture PDF narrative'))});
 const tinyBundle=parseSourceBuffer(fixture('tiny-bundle.zip'),{filePath:'tiny-bundle.zip'});
 check('ZIP catalog bundle ingest fixture',()=>assert.equal(tinyBundle.items[0].primaryUrl,'https://example.com/bundle'));
 check('CSV ingest fixture',()=>assert.equal(parseSourceBuffer(Buffer.from('Name,Primary URL\nCSV Fixture,https://example.com/csv\n'),{filePath:'x.csv'}).items.length,1));
 check('TSV ingest fixture',()=>assert.equal(parseSourceBuffer(Buffer.from('Name\tPrimary URL\nTSV Fixture\thttps://example.com/tsv\n'),{filePath:'x.tsv'}).items.length,1));
 check('JSON ingest fixture',()=>assert.equal(parseSourceBuffer(Buffer.from('{"items":[{"name":"JSON Fixture","primaryUrl":"https://example.com/json"}]}'),{filePath:'x.json'}).items.length,1));
 check('Markdown narrative ingest fixture',()=>assert(parseSourceBuffer(Buffer.from('# Guide\nNarrative markdown'),{filePath:'x.md'}).documents[0].text.includes('Narrative markdown')));
 const fake={cookies:{get:async()=>[{name:'SID',value:'fixture'}]}};
 const fakeGoogleRequest=async(_url,opts={})=>{const dynamic=await opts.headersForUrl?.('https://docs.google.com/spreadsheets/d/fixture_sheet/export?format=xlsx');assert(/SID=fixture/.test(dynamic?.Cookie||''));return{status:200,headers:{'content-type':'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet','etag':'"fixture-v1"'},buffer:fixture('tiny-catalog.xlsx')}};
 const authTmp=fs.mkdtempSync(path.join(os.tmpdir(),'enderloom-google-auth-')),authStore=new CatalogStore({rootDir:root,userDataDir:authTmp,liveSession:{cookies:{get:async()=>[]}},googleRequest:async()=>({status:401,headers:{},buffer:Buffer.alloc(0)}),testMode:true});await authStore.init();const authResult=await authStore.addGoogleSource('https://docs.google.com/spreadsheets/d/private_fixture/edit',{mode:'new'});check('Private Google source reports sign-in without inventing data',()=>{assert.equal(authResult.status,'sign-in-required');const source=authStore.entry(authResult.catalogId).sources[0];assert.equal(source.status,'sign-in-required');assert.equal(authStore.loadSnapshot(authResult.catalogId).items.length,0)});authStore.dispose();
 // Cache validators must describe successfully imported data, never a failed response.
 const retryTmp=fs.mkdtempSync(path.join(os.tmpdir(),'enderloom-refresh-retry-'));
 let reply={status:200,headers:{etag:'"good"','last-modified':'Wed, 11 Nov 2026 00:00:00 GMT'},buffer:fixture('tiny-catalog.xlsx')};
 const requests=[];
 const retryStore=new CatalogStore({rootDir:root,userDataDir:retryTmp,liveSession:fake,testMode:true,googleRequest:async(_url,options)=>{requests.push(options.headers);return reply}});
 await retryStore.init();
 const added=await retryStore.addGoogleSource('https://docs.google.com/spreadsheets/d/retry_fixture/edit',{mode:'new'});
 const retryId=added.catalogId,rs=retryStore.entry(retryId).sources[0];
 const lastGood=JSON.stringify(retryStore.loadSnapshot(retryId).items);
 reply={status:200,headers:{etag:'"broken"','last-modified':'Thu, 12 Nov 2026 00:00:00 GMT'},buffer:Buffer.from('not a workbook')};
 await assert.rejects(retryStore.refreshSource(retryId,rs.id));
 check('Failed Google parse retains last-good validators and catalog',()=>{assert.equal(rs.etag,'"good"');assert.equal(rs.lastModified,'Wed, 11 Nov 2026 00:00:00 GMT');assert.equal(rs.status,'error');assert.equal(JSON.stringify(retryStore.loadSnapshot(retryId).items),lastGood);const saved=JSON.parse(fs.readFileSync(retryStore.registryFile));assert.equal(saved.catalogs.find(x=>x.id===retryId).sources[0].etag,'"good"')});
 reply={status:200,headers:{etag:'"login"','content-type':'text/html'},buffer:Buffer.from('<html>Sign in</html>')};
 await retryStore.refreshSource(retryId,rs.id);
 check('Google sign-in response cannot poison refresh validators',()=>{assert.equal(rs.etag,'"good"');assert.equal(rs.status,'sign-in-required');assert.equal(requests.at(-1)['If-None-Match'],'"good"')});
 reply={status:200,headers:{etag:'"recovered"'},buffer:fixture('tiny-catalog.xlsx')};
 const recovered=await retryStore.refreshSource(retryId,rs.id);
 check('Successful same-data retry commits new validators and clears obsolete date',()=>{assert.equal(recovered.changed,false);assert.equal(rs.etag,'"recovered"');assert.equal(rs.lastModified,'');assert.equal(rs.status,'current');assert.equal(requests.at(-1)['If-None-Match'],'"good"')});
 reply={status:304,headers:{},buffer:Buffer.alloc(0)};
 const cached=await retryStore.refreshSource(retryId,rs.id);
 check('Validated retry supports subsequent conditional no-op',()=>{assert.equal(cached.conditional,true);assert.equal(requests.at(-1)['If-None-Match'],'"recovered"');assert(!('If-Modified-Since' in requests.at(-1)));assert.equal(JSON.stringify(retryStore.loadSnapshot(retryId).items),lastGood)});
 // A 304 is only proof when the conditional header corresponds to an imported checkpoint.
 const beforeUnconditional=fs.readFileSync(retryStore.entry(retryId).snapshotFile,'utf8');
 delete rs.lastSemanticHash;retryStore.saveRegistry();
 reply={status:304,headers:{},buffer:Buffer.alloc(0)};
 await assert.rejects(retryStore.refreshSource(retryId,rs.id),/304 without a verified local source checkpoint/);
 check('Legacy validator cannot claim a fresh source without a validated checkpoint',()=>{
   assert(!('If-None-Match' in requests.at(-1)));assert(!('If-Modified-Since' in requests.at(-1)));
   assert.equal(rs.status,'error');assert.equal(rs.etag,'"recovered"');
   assert.equal(fs.readFileSync(retryStore.entry(retryId).snapshotFile,'utf8'),beforeUnconditional);
 });
 for(const status of [204,206]){
   reply={status,headers:{etag:'"partial"'},buffer:fixture('tiny-catalog.xlsx')};
   await assert.rejects(retryStore.refreshSource(retryId,rs.id),/complete export is required/);
   check('HTTP '+status+' cannot replace verified export data or validators',()=>{
     assert.equal(rs.status,'error');assert.equal(rs.etag,'"recovered"');
     assert.equal(fs.readFileSync(retryStore.entry(retryId).snapshotFile,'utf8'),beforeUnconditional);
   });
 }
 reply={status:200,headers:{etag:'"full-retry"'},buffer:fixture('tiny-catalog.xlsx')};
 await retryStore.refreshSource(retryId,rs.id);
 check('Complete retry recovers legacy checkpoint without losing items',()=>{
   assert(!('If-None-Match' in requests.at(-1)));assert.equal(rs.status,'current');
   assert.equal(rs.etag,'"full-retry"');assert.ok(rs.lastSemanticHash);
   assert(Object.prototype.hasOwnProperty.call(retryStore.loadSnapshot(retryId).sourceMeta,rs.id));
   assert.equal(JSON.stringify(retryStore.loadSnapshot(retryId).items),lastGood);
 });
 reply={status:304,headers:{},buffer:Buffer.alloc(0)};
 const recovered304=await retryStore.refreshSource(retryId,rs.id);
 check('Rebuilt checkpoint supports genuine conditional response',()=>{assert.equal(recovered304.conditional,true);assert.equal(requests.at(-1)['If-None-Match'],'"full-retry"')});
 // A remembered semantic hash and an in-memory cache cannot stand in for a missing durable snapshot.
 const fixtureSnapshot=retryStore.entry(retryId).snapshotFile;
 fs.unlinkSync(fixtureSnapshot); // This is the disposable retryTmp fixture only.
 reply={status:304,headers:{},buffer:Buffer.alloc(0)};
 await assert.rejects(retryStore.refreshSource(retryId,rs.id),/304 without a verified local source checkpoint/);
 check('Conditional response cannot claim a missing snapshot is current',()=>{
   assert(!('If-None-Match' in requests.at(-1)));assert.equal(rs.status,'error');assert(!fs.existsSync(fixtureSnapshot));
 });
 reply={status:200,headers:{etag:'"snapshot-rebuilt"'},buffer:fixture('tiny-catalog.xlsx')};
 await retryStore.refreshSource(retryId,rs.id);
 check('Same-data full export rebuilds missing durable snapshot',()=>{
   assert(!('If-None-Match' in requests.at(-1)));assert.equal(rs.status,'current');
   assert(fs.existsSync(fixtureSnapshot));assert.equal(rs.etag,'"snapshot-rebuilt"');
   assert.equal(JSON.stringify(retryStore.loadSnapshot(retryId).items),lastGood);
 });
 // Rendering can fail after the imported snapshot and validators are durable.
 await retryStore.activate(retryId);
 const render=retryStore.renderActive.bind(retryStore);
 const updates=[];retryStore.on('active-updated',event=>updates.push(event));
 const changedBook=new ExcelJS.Workbook();const sheet=changedBook.addWorksheet('Catalog');
 sheet.addRow(['Name','Primary URL']);sheet.addRow(['Recovered Visible Card','https://example.com/recovered']);
 reply={status:200,headers:{etag:'"render-retry"'},buffer:Buffer.from(await changedBook.xlsx.writeBuffer())};
 retryStore.renderActive=async()=>{throw new Error('injected render failure')};
 await assert.rejects(retryStore.refreshSource(retryId,rs.id),/injected render failure/);
 check('Render failure preserves durable snapshot without announcing visible update',()=>{assert(retryStore.loadSnapshot(retryId).items.some(x=>x.name==='Recovered Visible Card'));assert(!fs.readFileSync(retryStore.runtimePath(),'utf8').includes('Recovered Visible Card'));assert.equal(updates.length,0)});
 retryStore.renderActive=render;reply={status:304,headers:{},buffer:Buffer.alloc(0)};
 await retryStore.refreshSource(retryId,rs.id);
 check('Conditional refresh repairs persisted-but-unrendered catalog',()=>{assert(fs.readFileSync(retryStore.runtimePath(),'utf8').includes('Recovered Visible Card'));assert.equal(updates.length,1);assert.equal(rs.status,'current');assert(!retryStore.entry(retryId).renderPending)});
 await retryStore.refreshSource(retryId,rs.id);
 check('Healthy conditional refresh does not reload visible catalog',()=>assert.equal(updates.length,1));

 sheet.addRow(['Second Recovered Card','https://example.com/second']);
 reply={status:200,headers:{etag:'"render-second"'},buffer:Buffer.from(await changedBook.xlsx.writeBuffer())};
 retryStore.renderActive=async()=>{throw new Error('injected second render failure')};
 await assert.rejects(retryStore.refreshSource(retryId,rs.id),/injected second render failure/);
 check('Pending render survives in registry after repeated failure',()=>{const saved=JSON.parse(fs.readFileSync(retryStore.registryFile));assert.equal(saved.catalogs.find(x=>x.id===retryId).renderPending,true)});
 await assert.rejects(retryStore.refreshSource(retryId,rs.id),/injected second render failure/);
 check('Unchanged retry cannot falsely clear failed render status',()=>{assert.equal(rs.status,'error');assert.equal(updates.length,1);assert.equal(retryStore.entry(retryId).renderPending,true)});
 retryStore.renderActive=render;await retryStore.refreshSource(retryId,rs.id);
 check('Same-data 200 retry renders saved snapshot and announces update',()=>{assert(fs.readFileSync(retryStore.runtimePath(),'utf8').includes('Second Recovered Card'));assert.equal(updates.length,2);assert(!retryStore.entry(retryId).renderPending)});
 // Pending inactive catalogs are repaired when activated, including after restart.
 await retryStore.activate('mob-girl');sheet.addRow(['Inactive Saved Card','https://example.com/inactive']);
 reply={status:200,headers:{etag:'"inactive"'},buffer:Buffer.from(await changedBook.xlsx.writeBuffer())};
 await retryStore.refreshSource(retryId,rs.id);
 check('Inactive refresh preserves active view and durable pending render',()=>{assert.equal(updates.length,2);assert.equal(retryStore.entry(retryId).renderPending,true);assert.equal(retryStore.entry().id,'mob-girl')});
 retryStore.dispose();
 const restarted=new CatalogStore({rootDir:root,userDataDir:retryTmp,liveSession:fake,testMode:true,googleRequest:async()=>reply});await restarted.init();
 await restarted.activate(retryId);
 check('Restart and activation render latest saved cards and clear pending flag',()=>{assert(fs.readFileSync(restarted.runtimePath(),'utf8').includes('Inactive Saved Card'));assert(!restarted.entry().renderPending);assert(!JSON.parse(fs.readFileSync(restarted.registryFile)).catalogs.find(x=>x.id===retryId).renderPending)});
 restarted.dispose();

 const legacyTmp=fs.mkdtempSync(path.join(os.tmpdir(),'catalog-companion-legacy-')),legacyDir=path.join(legacyTmp,'catalog-workspace'),legacyData=path.join(legacyDir,'data');fs.mkdirSync(legacyData,{recursive:true});
 const legacyCsv=path.join(legacyTmp,'legacy.csv');fs.writeFileSync(legacyCsv,'Name,Primary URL\nLegacy Project,https://example.com/legacy\n');
 const legacyCustom=path.join(legacyData,'legacy-custom.json');fs.writeFileSync(legacyCustom,JSON.stringify({id:'legacy-custom',title:'Legacy Custom',items:[{id:'legacy-1',name:'Legacy Project',primaryUrl:'https://example.com/legacy'}],assets:{},documents:[]}));
 fs.writeFileSync(path.join(legacyDir,'registry.json'),JSON.stringify([{id:'mob-girls',title:'Mob Girls',sources:[{id:'mg-local-extra',localPath:legacyCsv,role:'structured',export:'csv',name:'Legacy local source'}]},{id:'legacy-custom',title:'Legacy Custom',dataFile:legacyCustom,sources:[{id:'legacy-source',localPath:legacyCsv,role:'structured',export:'csv',name:'Legacy CSV'}]}]));
 fs.writeFileSync(path.join(legacyTmp,'session.json'),JSON.stringify({currentCatalogId:'mob-girls'}));
 const legacyStore=new CatalogStore({rootDir:root,userDataDir:legacyTmp,liveSession:fake,googleRequest:fakeGoogleRequest,testMode:true});await legacyStore.init();
 check('1.2 workspace migration marker',()=>assert(legacyStore.registry.migrations.includes('catalog-workspace-v1.2')));
 check('1.2 active Mob Girls maps to Mob Girl',()=>assert.equal(legacyStore.registry.activeCatalogId,'mob-girl'));
 check('1.2 custom catalog migrates',()=>{assert(legacyStore.entry('legacy-custom'));assert.equal(legacyStore.loadSnapshot('legacy-custom').items.length,1);assert.equal(legacyStore.entry('legacy-custom').sources[0].location,'local')});
 check('1.2 builtin extra source migrates',()=>assert(legacyStore.entry('mob-girl').sources.some(x=>x.id==='mg-local-extra'&&x.path===legacyCsv)));legacyStore.dispose();
 const tmp=fs.mkdtempSync(path.join(os.tmpdir(),'mob-companion-qa-'));
 const store=new CatalogStore({rootDir:root,userDataDir:tmp,liveSession:fake,googleRequest:fakeGoogleRequest,testMode:true});await store.init();
 check('Registry seeds two catalogs',()=>assert(store.summary().catalogs.some(x=>x.id==='mob-variety')&&store.summary().catalogs.some(x=>x.id==='mob-girl')));
 await store.activate('mob-girl');check('Hot switch Mob Girl',()=>assert.equal(store.loadSnapshot().items.length,312));
 const csv=path.join(tmp,'hot.csv');fs.writeFileSync(csv,'Name,Category,Primary URL\nAlpha,Test,https://example.com/alpha\nBeta,Test,https://example.com/beta\n');
 await store.addLocalFiles([csv],{mode:'smart'});const hotId=store.summary().activeCatalogId;check('Hot-drop creates catalog',()=>assert.equal(store.loadSnapshot(hotId).items.length,2));
 const hotMtimeBefore=fs.statSync(csv).mtimeMs;fs.writeFileSync(csv,'Name,Category,Primary URL\nAlpha,Test,https://example.com/alpha\nBeta,Test,https://example.com/beta\nGamma,Test,https://example.com/gamma\n');const bumped=new Date(hotMtimeBefore+5000);fs.utimesSync(csv,bumped,bumped);
 await waitFor(()=>store.loadSnapshot(hotId).items.length===3);check('Local watcher hot refreshes',()=>assert.equal(store.loadSnapshot(hotId).items.length,3));
 const groupXlsx=path.join(tmp,'group.xlsx'),groupDoc=path.join(tmp,'group.docx'),groupPdf=path.join(tmp,'group.pdf');fs.copyFileSync(path.join(fixtures,'tiny-catalog.xlsx'),groupXlsx);fs.copyFileSync(path.join(fixtures,'tiny-guide.docx'),groupDoc);fs.copyFileSync(path.join(fixtures,'tiny-guide.pdf'),groupPdf);
 await store.addLocalFiles([groupXlsx,groupDoc,groupPdf],{mode:'new'});const groupedId=store.summary().activeCatalogId,grouped=store.loadSnapshot(groupedId);check('Grouped hot-drop is one catalog',()=>{assert.equal(grouped.items.length,2);assert.equal(store.entry(groupedId).sources.length,3);assert.equal(grouped.documents.length,2)});
 await store.addGoogleSource('https://docs.google.com/spreadsheets/d/fixture_sheet/edit',{catalogId:groupedId,role:'primary'});check('Google cookie-bridged Node transport refreshes structured source',()=>assert.equal(store.loadSnapshot(groupedId).items.length,2));
 const gsrc=store.entry(groupedId).sources.find(x=>x.location==='google');gsrc.etag='';const repeat=await store.refreshSource(groupedId,gsrc.id,{reason:'qa-repeat'});check('Unchanged Google source is zero-loss no-op',()=>assert.equal(repeat.changed,false));
 const runtime=store.runtimePath(groupedId);check('Runtime HTML generated',()=>{const h=fs.readFileSync(runtime,'utf8');assert(h.includes('Fixture Alpha'));assert(!h.includes('__BUILD_JSON__'));assert(!h.includes('__DATA_JSON__'));assert(h.includes('data-live-media-role'));assert(!h.includes('data:image/'))});
 check('Mob Girl PDF retained as fixed source',()=>{const pdf=mg.sources.find(x=>x.role==='fixed'&&x.format==='pdf');assert(pdf);assert(mg.documents.some(d=>d.sourceId===pdf.id))});
 const allSummary=await store.refreshAllCatalogs();check('Refresh all catalogs command path',()=>assert.equal(allSummary.catalogs.length,store.registry.catalogs.length));
 store.dispose();
 const watchResult=await require('./catalog-watch-qa')();
 check('Bounded automatic local watcher recovery and cancellation',()=>assert(watchResult.passed));
 console.log(JSON.stringify({passed:checks.every(x=>x.ok),checks},null,2));
})().catch(e=>{console.error(JSON.stringify({passed:false,checks,error:e.stack},null,2));process.exit(1)});
