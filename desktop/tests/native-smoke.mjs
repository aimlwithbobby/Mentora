// Build the dedicated test executable first. Never pass a normal user executable.
import { chromium, expect } from "@playwright/test";
import { spawn } from "node:child_process";
import { mkdtemp } from "node:fs/promises";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { setTimeout as delay } from "node:timers/promises";

const marker = "Orchid-742 " + Date.now();
const profile = await mkdtemp(join(tmpdir(), "mentora-smoke-"));
async function run(write) {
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
    if (write) {
      await page.getByLabel("New note").fill(marker);
      await page.getByRole("button", {name:"Save note"}).click();
      await expect(page.getByRole("status")).toHaveText("Saved on this device.");
    }
    await expect(page.locator("article").first()).toHaveText(marker);
  } finally {
    if (browser) await browser.close();
    if (child.exitCode === null) child.kill();
    await delay(2000);
  }
}
await run(true);
await run(false);
console.log("Native note survived process restart.");

