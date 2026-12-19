<script lang="ts">
  import { onMount } from "svelte";
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import "./study.css";

  const native = isTauri();
  let notes = $state<string[]>([]);
  let draft = $state("");
  let busy = $state(false);
  let message = $state("");

  async function refresh() {
    try {
      notes = await invoke<string[]>("recent_notes");
    } catch {
      message = "Couldn't load recent notes. Reopen the app to try again.";
    }
  }

  onMount(() => { if (native) void refresh(); });

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (busy || !draft.trim()) return;
    busy = true;
    try {
      if (native) {
        await invoke("save_note", { body: draft.trim() });
        message = "Saved on this device.";
        await refresh();
      } else {
        notes = [draft.trim(), ...notes].slice(0, 20);
        message = "Added to this preview until reload.";
      }
      draft = "";
    } catch {
      message = "Couldn't save your note. Check disk space and try again.";
    } finally {
      busy = false;
    }
  }
</script>

<header class="flex items-center justify-between">
  <strong class="flex items-center gap-3">
    <svg width="32" height="32" viewBox="0 0 32 32" aria-hidden="true">
      <rect width="32" height="32" rx="10" fill="#184f43"/>
      <path d="M6 8q5 0 9 3v14q-5-3-9-3zm20 0q-5 0-9 3v14q5-3 9-3z" fill="#e1f6cc"/>
    </svg>Mentora
  </strong>
  <span>{native ? "On this device" : "Browser preview"}</span>
</header>
<main>
  <p class="eyebrow">STUDY NOTEBOOK</p>
  <h1>What did you learn?</h1>
  <p>{native ? "Your notes stay on this computer." : "Preview notes disappear on reload. The desktop app saves notes locally."}</p>
  <form onsubmit={save}>
    <label for="note">New note</label>
    <textarea id="note" bind:value={draft} disabled={busy} maxlength="4000" rows="5"
      placeholder="Write a key idea or a question to revisit…"></textarea>
    <div class="flex items-center justify-between gap-2">
      <small>{draft.length} / 4000</small>
      <button disabled={busy || !draft.trim()}>{busy ? "Saving…" : native ? "Save note" : "Add preview note"}</button>
    </div>
  </form>
  <p role="status">{message}</p>
  <h2>Recent notes</h2>
  {#each notes as note}
    <article>{note}</article>
  {:else}
    <p>Your first note will appear here.</p>
  {/each}
</main>
