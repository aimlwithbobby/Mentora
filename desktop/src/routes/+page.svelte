<script lang="ts">
  import { onMount, tick } from "svelte";
  import { native, request, type Action, type Note, type View } from "$lib/notebook";
  import "./study.css";
  import Documents from "$lib/Documents.svelte";
  let library = $state(false);

  type Mode = "create" | "rename" | "remove" | "delete" | "discard";
  let view = $state<View>();
  let subject = $derived(view?.subjects.find(s=>s.id === view?.active));
  let query = $state("");
  let draft = $state("");
  let edit = $state<number|null>(null);
  let busy = $state(false);
  let message = $state("");
  let error = $state("");
  let dialog = $state<HTMLDialogElement>()!;
  let editor = $state<HTMLTextAreaElement>()!;
  let mode = $state<Mode>("create");
  let name = $state("");
  let target = $state<Note>();
  let pending: Action = {kind:"read"};
  let timer: ReturnType<typeof setTimeout>;
  let generation = 0;
  let dirty = $derived(edit !== null || !!draft.trim());
  const titles = {create:"New subject",rename:"Rename subject",remove:"Delete subject",delete:"Delete note",discard:"Discard draft"};
  const date = new Intl.DateTimeFormat(undefined,{dateStyle:"medium",timeStyle:"short"});

  async function load(page=0) {
    const token = ++generation;
    try {
      const result = await request({kind:"read"},query,page);
      if(token === generation) { view=result; error=""; }
    } catch(e) { if(token === generation) error=String(e); }
  }
  onMount(()=>{ void load(); return ()=>clearTimeout(timer); });
  function search(){
    clearTimeout(timer);
    generation++;
    message="";
    timer=setTimeout(()=>load(),170);
  }
  function reset(){draft="";edit=null;}
  async function change(action:Action, notice:string){
    if(busy || !view) return;
    clearTimeout(timer);
    generation++;
    busy=true; error=""; message="";
    const move=["create","select","remove"].includes(action.kind);
    const restart=move || action.kind==="save";
    try {
      view=await request(action,restart?"":query,restart?0:view.page);
      if(restart){ query=""; reset(); }
      if(action.kind==="delete" && action.id===edit) reset();
      message=view.exported ? "Exported all subject notes to "+view.exported : notice;
      if(dialog.open) dialog.close();
    } catch(e){error=String(e);}
    finally {busy=false;}
  }
  async function open(which:Mode,note?:Note){
    mode=which; name=which==="rename"?subject!.name:""; target=note;
    error=""; message="";
    await tick();
    dialog.showModal();
  }
  function select(id:number){
    if(id===view?.active) return;
    pending={kind:"select",id};
    if(dirty) void open("discard");
    else void change(pending,"");
  }
  function confirm(event:SubmitEvent){
    event.preventDefault();
    if(!subject) return;
    const {id,count}=subject;
    if(mode==="discard") void change(pending,"");
    if(mode==="delete") void change({kind:"delete",subject:id,id:target!.id},"Note deleted.");
    if(mode==="remove") void change({kind:"remove",id,count},"Subject deleted.");
    if(mode==="create") void change({kind:"create",name},"Subject created.");
    if(mode==="rename") void change({kind:"rename",name,id},"Subject renamed.");
  }
  function save(event:SubmitEvent){
    event.preventDefault();
    if(!subject || !draft.trim()) return;
    void change({kind:"save",subject:subject.id,id:edit,body:draft},edit?"Changes saved.":native?"Saved on this device.":"Added until reload.");
  }
</script>

<header>
  <strong><img src="/book.svg" width="32" height="32" alt="" />Mentora</strong>
  <span class="badge">{native?"On this device":"Browser preview · temporary"}</span>
</header>
{#if view && subject}
<div class={{shell:true, compact:view.compact}}>
  <aside>
    <div class="row"><h2>Subjects</h2><button class="new" disabled={busy} onclick={()=>open("create")}>+ New subject</button></div>
    <nav aria-label="Subjects">
      {#each view.subjects as item (item.id)}
        <button class={{chosen:item.id===view.active}} aria-current={item.id===view.active?"page":undefined}
          disabled={busy} onclick={()=>select(item.id)}>
          <span>{item.name}</span><small>{item.count}</small>
        </button>
      {/each}
    </nav>
    <label class="pref"><input type="checkbox" checked={view.compact} disabled={busy}
      onchange={e=>change({kind:"compact",value:e.currentTarget.checked},"Layout updated.")}/> Compact notes</label>
  </aside>
  <main>
    <div class="row"><p class="eyebrow">STUDY NOTEBOOK</p>
      <div class="tools">
        <button disabled={busy} onclick={()=>open("rename")}>Rename</button>
        <button class="danger" disabled={busy || view.subjects.length===1} title="Keep at least one subject" onclick={()=>open("remove")}>Delete subject</button>
      </div>
    </div>
    <h1>{subject.name}</h1>
    {#if !native}<p class="hint">Preview notes disappear on reload. Use the desktop app to keep them.</p>{/if}
    <div class="switch" role="group" aria-label="Workspace">
      <button aria-pressed={!library} onclick={()=>library=false}>Notes</button>
      <button aria-pressed={library} onclick={()=>library=true}>Documents</button>
    </div>
    {#if library}
      {#if native}
        {#key subject.id}<Documents subject={subject.id}/>{/key}
      {:else}
        <p class="empty">Open the Mentora desktop app to import and search documents locally.</p>
      {/if}
    {:else}
    <form class="composer" onsubmit={save}>
      <label for="note">{edit?"Edit note":"New note"}</label>
      <textarea bind:this={editor} id="note" bind:value={draft} disabled={busy} maxlength="4000" rows="3"
        placeholder="Capture an idea or a question to revisit…"></textarea>
      <div class="row"><small>{draft.length} / 4000</small>
        <div class="tools">
          {#if edit}<button type="button" disabled={busy} onclick={reset}>Cancel edit</button>{/if}
          <button class="primary" disabled={busy || !draft.trim()}>{edit?"Save changes":native?"Save note":"Add preview note"}</button>
        </div>
      </div>
    </form>
    <p role="status">{message}</p>
    {#if error && !dialog?.open}<div role="alert">{error} <button onclick={()=>load()}>Reload</button></div>{/if}
    <div class="row"><h2>Your notes <small>({view.total})</small></h2>
      <button disabled={busy || !subject.count} onclick={()=>change({kind:"export",subject:subject!.id},"")}>Export subject ↓</button>
    </div>
    <input type="search" aria-label="Search notes" placeholder="Search notes in this subject" bind:value={query} oninput={search} disabled={busy} maxlength="4000"/>
    {#each view.notes as note (note.id)}
      <article>
        <p>{note.body}</p>
        <div class="row"><small>{date.format(new Date(note.updated.replace(" ","T")+"Z"))}</small>
          <div class="tools">
            <button disabled={busy || dirty} title="Save or clear the current draft before editing" onclick={()=>{edit=note.id;draft=note.body;editor.focus();editor.scrollIntoView({block:"center"});message="";}}>Edit</button>
            <button class="danger" disabled={busy} onclick={()=>open("delete",note)}>Delete</button>
          </div>
        </div>
      </article>
    {:else}
      <p class="empty">{query.trim()?"No matching notes. Try another phrase.":"Your first note will appear here."}</p>
    {/each}
    {#if view.total>10}
      <div class="row pages">
        <button disabled={busy || !view.page} onclick={()=>load(view!.page-1)}>Previous</button>
        <small>Page {view.page+1} of {Math.ceil(view.total/10)}</small>
        <button disabled={busy || (view.page+1)*10>=view.total} onclick={()=>load(view!.page+1)}>Next</button>
      </div>
    {/if}
    {/if}
    {#if library && error}<p role="alert">{error}</p>{/if}
  </main>
</div>
{:else}
  <main>{#if error}<p role="alert">{error}</p><button onclick={()=>load()}>Retry</button>{:else}Opening notebook…{/if}</main>
{/if}

<dialog bind:this={dialog} aria-labelledby="dialog-title" oncancel={e=>{if(busy)e.preventDefault();else error="";}}>
  <form onsubmit={confirm}>
    <h2 id="dialog-title">{titles[mode]}</h2>
    {#if mode==="create" || mode==="rename"}
      <label for="subject">Subject name</label>
      <input id="subject" bind:value={name} maxlength="60" required disabled={busy}/>
      {#if mode==="create" && dirty}<p>Creating a new subject will discard your current draft.</p>{/if}
    {:else if mode==="remove"}
      <p>Delete “{subject?.name}” and all {subject?.count} notes, including all imported documents for this subject? This also clears your current draft. This cannot be undone.</p>
    {:else if mode==="delete"}
      <p>Permanently delete this note?</p><blockquote>{target?.body.slice(0,100)}</blockquote>
    {:else}
      <p>Switching subjects will discard your unsaved changes.</p>
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
    <div class="tools">
      <button type="button" disabled={busy} onclick={()=>{error="";dialog.close();}}>Cancel</button>
      <button class={{primary:true, remove:["remove","delete","discard"].includes(mode)}}
        disabled={busy || (["create","rename"].includes(mode) && !name.trim())}>
        {mode==="create"?"Create subject":mode==="rename"?"Save name":mode==="discard"?"Discard and switch":"Delete permanently"}
      </button>
    </div>
  </form>
</dialog>
