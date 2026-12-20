import { expect, test } from "@playwright/test";

test("browser preview keeps plain text only until reload", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 720 });
  await page.goto("http://127.0.0.1:1420");
  const input = page.getByLabel("New note");
  const add = page.getByRole("button", { name: "Add preview note" });
  await input.fill("  ");
  await expect(add).toBeDisabled();
  const text = "<b>Orchid 742</b> — अध्ययन";
  await input.fill(text);
  await add.click();
  await expect(page.locator("article p")).toHaveText(text);
  await expect(input).toHaveValue("");
  await page.reload();
  await expect(page.getByText("Your first note will appear here.")).toBeVisible();
});


test("subject isolation, validation, draft protection and destructive confirmations", async ({page})=>{
  await page.goto("http://127.0.0.1:1420");
  const click=(name:string)=>page.getByRole("button",{name,exact:true}).click();
  const input=page.getByLabel("New note");
  await input.fill("Private to General");
  await click("Add preview note");
  await click("+ New subject");
  await page.getByLabel("Subject name").fill(" general ");
  await click("Create subject");
  await expect(page.locator("dialog")).toContainText("already exists");
  await page.getByLabel("Subject name").fill("Physics");
  await click("Create subject");
  await expect(page.locator("h1")).toHaveText("Physics");
  await expect(page.locator("article")).toHaveCount(0);
  await input.fill("Unsaved work");
  await page.locator("nav button").first().click();
  await click("Cancel");
  await expect(input).toHaveValue("Unsaved work");
  await click("Add preview note");
  await click("Delete");
  await click("Cancel");
  await expect(page.locator("article p")).toHaveText("Unsaved work");
  await click("Delete subject");
  await click("Cancel");
  await expect(page.locator("h1")).toHaveText("Physics");
  await click("Delete subject");
  await click("Delete permanently");
  await expect(page.locator("article p")).toHaveText("Private to General");
  await expect(page.getByRole("button",{name:"Delete subject"})).toBeDisabled();
});
