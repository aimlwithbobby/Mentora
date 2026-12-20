<script lang="ts">
 import { invoke } from "@tauri-apps/api/core";
 import { onMount, tick } from "svelte";

 let {subject}:{subject:number}=$props();
 type Doc={id:number;name:string;status:"ready"|"indexing"|"failed";bytes:number;count:number;error:string|null};
 type Hit={id:number;name:string;locator:string;ordinal:number;snippet:string};
 type Passage={body:string;locator:string};
 let files=$state<Doc[]>([]);
 let hits=$state<Hit[]>([]);
 let term=$state("");
 let filter=$state<number|null>(null);
 let busy=$state(false);
 let waiting=$state(false);
 let loaded=$state(false);
 let error=$state("");
 let notice=$state("");
 let target=$state<Doc>();
 let passage=$state<Passage>();
 let offset=$state(0);
 let reader=$state<HTMLDialogElement>()!;
 let confirm=$state<HTMLDialogElement>()!;
 let picker=$state<HTMLInputElement>()!;
 let searchInput=$state<HTMLInputElement>()!;
 let alive=true;
 let poll:ReturnType<typeof setTimeout>;
 let timer:ReturnType<typeof setTimeout>;
 let sequence=0;
 let listing=0;
 let indexing=$derived(files.some(d=>d.status==="indexing"));
 const call=<T,>(action:Record<string,unknown>)=>invoke<T>("documents",{subject,action});

 function search(delay=160){
   clearTimeout(timer);
   const token=++sequence;
   hits=[];
   waiting=!!term.trim();
   if(!waiting)return;
   timer=setTimeout(async()=>{
     try {
       const found=await call<Hit[]>({kind:"search",query:term,document:filter});
       if(token===sequence) hits=found;
     }catch(e){if(token===sequence)error=String(e)}
     finally {if(token===sequence)waiting=false}
   },delay);
 }
 async function refresh(){
   const ticket=++listing;
   clearTimeout(poll);
   try{
     const next=await call<Doc[]>({kind:"list"});
     if(ticket!==listing||!alive)return;
     const before=files.filter(d=>d.status==="ready").map(d=>d.id).join();
     files=next;loaded=true;
     if(filter!==null&&!next.some(d=>d.id===filter))filter=null;
     if(before!==next.filter(d=>d.status==="ready").map(d=>d.id).join())search(0);
     if(next.some(d=>d.status==="indexing"))poll=setTimeout(refresh,400);
   }catch(e){error=String(e)}
 }
 onMount(()=>{void refresh();return ()=>{alive=false;clearTimeout(poll);clearTimeout(timer);sequence++}});
 async function upload(){
   const file=picker.files?.[0];picker.value="";
   if(!file||busy)return;
   notice="";error="";
   if(!file.size||file.size>16*1024*1024){error="Choose a nonempty file up to 16 MiB.";return}
   busy=true;
   try{
     const name=new TextEncoder().encode(file.name);
     const payload=new Uint8Array(8+name.length+file.size);
     const header=new DataView(payload.buffer);
     header.setUint32(0,subject,true);
     header.setUint32(4,name.length,true);
     payload.set(name,8);
     payload.set(new Uint8Array(await file.arrayBuffer()),8+name.length);
     if(!alive)return;
     await invoke("import_document",payload);
     term="";filter=null;search();
     await refresh();
   } catch(e){error=String(e)}
   finally{busy=false}
 }
 async function show(id:number,index:number){
   const doc=files.find(d=>d.id===id);
   if(!doc)return;
   try{
     const p=await call<Passage>({kind:"preview",id,ordinal:index});
     if(!alive)return;
     target=doc;passage=p;offset=index;
     await tick();
     if(!reader.open)reader.showModal();
     reader.scrollTop=0;
   }catch(e){error=String(e);reader.close()}
 }
 async function remove(doc:Doc,cancel=false){
   busy=true;error="";notice="";
   try{
     await call({kind:cancel?"cancel":"remove",id:doc.id});
     hits=[];sequence++;
     target=undefined;passage=undefined;
     notice=cancel?"Import cancelled.":"Removed from Mentora. Your original file is unchanged.";
   }catch(e){error=String(e)}
   finally{busy=false;await refresh()}
 }
 function narrow(id:number|null){
   filter=id;error="";notice="";search(0);searchInput.focus();
 }
</script>

<section aria-label="Document library">
 <div class="row">
   <h2>Documents <small>({files.length})</small></h2>
   <input hidden type="file" bind:this={picker} accept=".pdf,.docx,.txt,.md,.markdown" onchange={upload} />
   <button class="primary" onclick={()=>picker.click()} disabled={busy||indexing}>+ Import document</button>
 </div>
 <p class="hint">Text PDFs, DOCX, TXT and Markdown · Up to 16 MiB each</p>
 <p class="hint">Mentora saves searchable text on this device. Your original stays where it is.</p>
 <input bind:this={searchInput} type="search" aria-label="Search documents" placeholder="Search this subject’s documents" bind:value={term} maxlength="240" oninput={()=>{error="";notice="";search()}}/>
 {#if filter!==null}
   <div class="row"><span>Searching {files.find(f=>f.id===filter)?.name}</span><button onclick={()=>narrow(null)}>All documents</button></div>
 {/if}
 {#if error}<p role="alert">{error} <button onclick={()=>{error="";void refresh()}}>Refresh</button></p>{/if}
 <p role="status">{busy?"Working…":waiting?"Searching…":notice}</p>
 {#if term.trim()}
   <div class="row"><h2>Matching passages</h2><button onclick={()=>{term="";search()}}>Clear search</button></div>
   {#if hits.length===50}<small>Showing the top 50 passages. Add words to narrow the results.</small>{/if}
   {#each hits as hit}
     <article>
      <strong>{hit.name}</strong> · {hit.locator}
      <p>{hit.snippet}</p>
      <button onclick={()=>show(hit.id,hit.ordinal)}>View source</button>
     </article>
   {:else}
     {#if !waiting&&!error}<p class="empty">No matching passages in the indexed text.</p>{/if}
   {/each}
 {:else}
   {#each files as doc (doc.id)}
     <article>
       <div class="row"><strong>{doc.name}</strong><span class="state">{doc.status==="ready"?"Ready":doc.status==="failed"?"Failed":"Indexing…"}</span></div>
       <small>{Math.max(1,Math.ceil(doc.bytes/1024))} KiB · {doc.count} {doc.count===1?"passage":"passages"}</small>
       {#if doc.error}<p role="alert">{doc.error}</p>{/if}
       <div class="tools">
        {#if doc.status==="ready"}
          <button onclick={()=>show(doc.id,0)}>Preview</button>
          <button onclick={()=>narrow(doc.id)}>Search file</button>
        {/if}
        {#if doc.status==="indexing"}
          <button disabled={busy} onclick={()=>remove(doc,true)}>Cancel import</button>
        {:else}
          <button class="danger" disabled={busy} onclick={()=>{target=doc;confirm.showModal()}}>Remove</button>
        {/if}
       </div>
     </article>
   {:else}
     {#if loaded}<p class="empty">Import a chapter to find passages offline.</p>{/if}
   {/each}
 {/if}
</section>
<dialog bind:this={reader} aria-label="Extracted text" onclose={()=>passage=undefined}>
  <div class="row"><h2>{target?.name}</h2><button onclick={()=>reader.close()}>Close</button></div>
  {#if passage && target}
   <small>{passage.locator} · Passage {offset+1} of {target.count}</small>
   <p class="body">{passage.body}</p>
   <div class="row">
    <button disabled={!offset} onclick={()=>show(target!.id,offset-1)}>Previous passage</button>
    <button disabled={offset+1>=target.count} onclick={()=>show(target!.id,offset+1)}>Next passage</button>
   </div>
  {/if}
</dialog>
<dialog bind:this={confirm} aria-label="Remove document">
 <h2>Remove {target?.name}?</h2>
 <p>This removes the extracted text and search results. The original file stays on your device.</p>
 <div class="tools"><button onclick={()=>confirm.close()}>Cancel</button>
 <button class="remove primary" onclick={()=>{confirm.close();void remove(target!)}}>Remove document</button></div>
</dialog>

<style>
 input[hidden]{display:none}
 .hint{margin:.5rem 0}
 .state{font-size:.78rem;font-weight:600;color:#245d4e;background:#e7f2e7;border-radius:1rem;padding:.2rem .7rem}
 .tools{margin-top:.5rem}
 dialog[aria-label="Extracted text"]{width:min(92%,650px);max-height:85vh}
 .body{white-space:pre-wrap;margin:1.4rem 0;line-height:1.75}
 article p{margin:.6rem 0}
 strong{max-width:100%;overflow-wrap:anywhere}
</style>
