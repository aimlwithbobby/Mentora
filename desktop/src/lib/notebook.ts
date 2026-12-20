import { invoke, isTauri } from "@tauri-apps/api/core";

export type Note = { id: number; body: string; updated: string };
type Subject = { id: number; name: string; count: number };
export type View = {
  active: number; subjects: Subject[]; notes: Note[]; total: number;
  page: number; compact: boolean; exported?: string;
};
export type Action =
  | {kind: "read"}
  | {kind: "select"; id: number}
  | {kind: "create"; name: string}
  | {kind: "rename"; id: number; name: string}
  | {kind: "remove"; id: number; count: number}
  | {kind: "compact"; value: boolean}
  | {kind: "save"; subject: number; id: number | null; body: string}
  | {kind: "delete"; subject: number; id: number}
  | {kind: "export"; subject: number};

export const native = isTauri();

// Browser preview has no filesystem or permanent library.
let next = 2;
let active = 1;
let compact = false;
const folders = new Map([[1, {name:"General", notes: [] as Note[]}]]);
function preview(action: Action, query: string, page: number): View {
  const folder = folders.get(active)!;
  let exported: string | undefined;
  if (action.kind === "create" || action.kind === "rename") {
    const name = action.name.trim();
    for (const [id, item] of folders) {
      if ((action.kind === "create" || id !== active) && item.name.toLowerCase() === name.toLowerCase())
        throw Error("That subject already exists.");
    }
    if (action.kind === "create") {
      active = next++;
      folders.set(active,{name,notes:[]});
    } else folder.name = name;
  } else if (action.kind === "select") active = action.id;
  else if (action.kind === "compact") compact = action.value;
  else if (action.kind === "remove" && folders.size > 1) {
    folders.delete(active);
    active = [...folders.keys()][0];
  } else if (action.kind === "save") {
    const body = action.body.trim();
    const updated = new Date().toISOString().slice(0,19).replace("T"," ");
    if (action.id === null) folder.notes.unshift({id:next++,body,updated});
    else Object.assign(folder.notes.find(n => n.id === action.id)!,{body,updated});
  } else if (action.kind === "delete") {
    folder.notes = folder.notes.filter(n=>n.id !== action.id);
  } else if (action.kind === "export") {
    const link = document.createElement("a");
    const text = [folder.name,...folder.notes.map(n=>n.updated+" UTC\n"+n.body)].join("\n\n");
    link.href = URL.createObjectURL(new Blob([text],{type:"text/plain;charset=utf-8"}));
    link.download = "Mentora-"+active+".txt";
    link.click();
    setTimeout(()=>URL.revokeObjectURL(link.href),1000);
    exported = link.download;
  }
  const subjects = [...folders].map(([id,item])=>({id,name:item.name,count:item.notes.length}));
  const matches = folders.get(active)!.notes.filter(n=>n.body.toLowerCase().includes(query.trim().toLowerCase()));
  page = Math.min(page, Math.max(0,Math.ceil(matches.length/10)-1));
  return {subjects,active,compact,page,notes:matches.slice(page*10,page*10+10),total:matches.length,exported};
}

export async function request(action: Action, query: string, page: number): Promise<View> {
  return native ? invoke<View>("workspace",{action,query,page}) : preview(action,query,page);
}
