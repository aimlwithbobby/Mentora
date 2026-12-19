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
  await expect(page.locator("article")).toHaveText(text);
  await expect(input).toHaveValue("");
  await page.reload();
  await expect(page.getByText("Your first note will appear here.")).toBeVisible();
});
