// Build the dedicated test executable first. Never pass a normal user executable.
import { chromium, expect } from "@playwright/test";
import { spawn } from "node:child_process";
import { mkdtemp, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { setTimeout as delay } from "node:timers/promises";

const marker = "Orchid-742 " + Date.now();
const profile = await mkdtemp(join(tmpdir(), "mentora-smoke-"));
async function run(step) {
  const port = 20000 + Math.floor(Math.random() * 20000);
  const child = spawn("src-tauri/target/debug/Mentora.exe", [], {
    windowsHide: true,
    env: {
      ...process.env,
      WEBVIEW2_USER_DATA_FOLDER: profile,
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--remote-debugging-port=" + port
    }
  });
  child.on("error", console.error);
  let browser;
  try {
    for (let i=0; i<100 && !browser; ++i) {
      if (child.exitCode !== null) throw Error("Test window exited early");
      await delay(300);
      try {
        browser = await chromium.connectOverCDP("http://127.0.0.1:" + port, { timeout: 1500 });
      } catch { /* WebView2 is still starting. */ }
    }
    if (!browser) throw Error("No test webview started");
    const context = browser.contexts()[0];
    const page = context.pages()[0] || await context.waitForEvent("page");
    await expect(page.getByText("On this device")).toBeAttached({timeout:15000});
    const id = await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("plugin:app|identifier"));
    if (id !== "org.mentora.smoketest") throw Error("Expected isolated test build");
    await expect(page.getByText("On this device")).toBeAttached();
    const click = name => page.getByRole("button",{name,exact:true}).click();
    page.setDefaultTimeout(10000);
    await context.setOffline(true);
    const heading = page.locator("h1");
    const notes = page.locator("article p");
    const search = page.getByLabel("Search notes");
    const subject = "Physics " + marker;
    const compact = page.getByRole("checkbox");
    if (step === 1) {
      await click("+ New subject");
      await page.getByLabel("Subject name").fill(marker);
      await click("Create subject");
      await expect(heading).toHaveText(marker);
      await click("Rename");
      await page.getByLabel("Subject name").fill(subject);
      await click("Save name");
      await expect(heading).toHaveText(subject);
      await page.getByLabel("New note").fill(marker);
      await click("Save note");
      await expect(notes).toHaveText(marker);
      await page.evaluate(async () => {
        const run = action => window.__TAURI_INTERNALS__.invoke("workspace",{action,query:"",page:0});
        const {active} = await run({kind:"read"});
        for(let i=2;i<=25;i++) await run({kind:"save",subject:active,id:null,body:"Lesson "+i});
      });
      await compact.check();
      await expect(page.locator(".compact")).toBeAttached();
      await expect(page.getByText("Page 1 of 3")).toBeAttached();
      await checkDocuments(page,step);
    } else {
      await expect(heading).toHaveText(subject);
      await expect(compact).toBeChecked();
      await checkDocuments(page,step);
      if (step===2) {
        await click("Next");
        await expect(page.getByText("Page 2 of 3")).toBeAttached();
        await click("Next");
        await expect(notes.last()).toHaveText(marker);
        await search.fill(marker);
        await expect(notes).toHaveCount(1);
        await click("Edit");
        await page.getByLabel("Edit note").fill("Revised "+marker);
        await click("Save changes");
        await expect(page.getByRole("status")).toHaveText("Changes saved.");
        await search.fill("Revised");
        await expect(notes).toHaveText(["Revised "+marker]);
        await click("Export subject ↓");
        const status = page.getByRole("status");
        await expect(status).toContainText("Exported all");
        const text = await readFile((await status.innerText()).split("notes to ")[1],"utf8");
        expect(text).toContain("Lesson 25");
        expect(text).toContain("Revised "+marker);
        await click("Delete");
        await click("Delete permanently");
        await expect(page.getByText("No matching notes. Try another phrase.")).toBeAttached();
      } else {
        await search.fill(marker);
        await expect(page.getByText("No matching notes. Try another phrase.")).toBeAttached();
        await click("Delete subject");
        await expect(page.locator("dialog")).toContainText("24 notes");
        await click("Delete permanently");
        await expect(heading).not.toHaveText(subject);
        await compact.uncheck();
      }
    }
  } finally {
    if (browser) await browser.close();
    if (child.exitCode === null) child.kill();
    await delay(2000);
  }
}
await run(1);
await run(2);
await run(3);
console.log("Day 3 native library and notebook passed across three launches.");
async function checkDocuments(page,step){
 const click = name => page.getByRole("button",{name,exact:true}).click();
 await click("Documents");
 const library=page.getByRole("region",{name:"Document library"});
 const picker=page.locator('input[type="file"]');
 const query=page.getByLabel("Search documents");
 const pdf=await readFile("src-tauri/fixtures/lesson.pdf.fixture");
 const card=name=>library.locator("article").filter({hasText:name});
 async function upload(name,buffer){
   await expect(page.getByRole("button",{name:"+ Import document"})).toBeEnabled();
   await picker.setInputFiles({name,mimeType:"application/octet-stream",buffer});
   await expect(card(name)).toContainText("Ready",{timeout:10000});
 }
 if(step===1){
   const original=join(profile,"cancel.txt");
   const contents="Sunflower cancellation fixture\n\n".repeat(19000);
   await writeFile(original,contents);
   await picker.setInputFiles(original);
   await click("Cancel import");
   await expect(card("cancel.txt")).toHaveCount(0);
   expect(await readFile(original,"utf8")).toBe(contents);
   await query.fill("Sunflower");
   await expect(library).toContainText("No matching passages");
   await click("Clear search");
   await upload("Lesson.pdf",pdf);
   await upload("Workbook.docx",await readFile("src-tauri/fixtures/lesson.docx.fixture"));
   await upload("Revision.md",Buffer.from("# Revision\n\nOrchid learns"));
   await upload("विज्ञान.txt",Buffer.from("Orchid सूर्य"));
   await picker.setInputFiles({name:"Duplicate.pdf",mimeType:"application/pdf",buffer:pdf});
   await expect(library.getByRole("alert")).toContainText("already exists");
   await query.fill("orchid");
   await expect(library.locator("article")).toHaveCount(4);
   await card("Lesson.pdf").getByText("View source").click();
   const reader=page.getByRole("dialog",{name:"Extracted text"});
   await expect(reader).toContainText("Page 2");
   await expect(reader).toContainText("photosynthesis");
   await click("Previous passage");
   await expect(reader).toContainText("Introduction");
   await click("Close");
 }else if(step===2){
   await expect(card("Lesson.pdf")).toContainText("Ready");
   await card("Lesson.pdf").getByText("Remove").click();
   await click("Cancel");
   await card("Lesson.pdf").getByText("Remove").click();
   await click("Remove document");
   await expect(card("Lesson.pdf")).toHaveCount(0);
   await query.fill("photosynthesis");
   await expect(library).toContainText("No matching passages");
 }else{
   await expect(card("Workbook.docx")).toContainText("Ready");
   await expect(card("cancel.txt")).toHaveCount(0);
   await expect(card("Lesson.pdf")).toHaveCount(0);
   await upload("Lesson.pdf",pdf);
   await card("Lesson.pdf").getByText("Search file").click();
   await query.fill("orchid");
   await expect(library.locator("article")).toHaveCount(1);
   await expect(library.locator("article")).toContainText("Page 2");
 }
 await click("Notes");
}
