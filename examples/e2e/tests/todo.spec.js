const { expect, test } = require("./fixtures.js");

test("adds a todo", async ({ page }) => {
  await page.goto("/");
  await expect(page).toHaveTitle("Todos");

  await page.getByPlaceholder("What needs to be done?").fill("buy milk");
  await page.keyboard.press("Enter");

  await expect(page.getByTestId("todo")).toHaveText(["buy milk"]);
});

test("adds todos in order", async ({ page }) => {
  await page.goto("/");
  const input = page.getByPlaceholder("What needs to be done?");

  for (const text of ["buy milk", "walk the dog", "ship it"]) {
    await input.fill(text);
    await input.press("Enter");
  }

  await expect(page.getByTestId("todo")).toHaveText([
    "buy milk",
    "walk the dog",
    "ship it",
  ]);
  await expect(input).toHaveValue("");
});
