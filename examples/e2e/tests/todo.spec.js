const { expect, test } = require("./fixtures.js");

const newTodo = (page) => page.getByTestId("new-todo");
const todoItems = (page) => page.getByTestId("todo");
const todoTexts = (page) => page.getByTestId("todo-text");

async function addTodo(page, text) {
  await newTodo(page).fill(text);
  await newTodo(page).press("Enter");
}

test.beforeEach(async ({ page }) => {
  await page.goto("/");
});

test("shows an empty todo list", async ({ page }) => {
  await expect(page).toHaveTitle("Todos");
  await expect(page.getByTestId("remaining")).toHaveText("0 items left");
  await expect(todoItems(page)).toHaveCount(0);
  await expect(page.getByTestId("empty")).toHaveText(
    "No todos yet. Add one above.",
  );
  await expect(page.getByTestId("clear-completed")).toBeDisabled();
});

test("adds a todo and clears the input", async ({ page }) => {
  await newTodo(page).fill("buy milk");
  await expect(newTodo(page)).toHaveValue("buy milk");

  await newTodo(page).press("Enter");

  await expect(todoItems(page)).toHaveCount(1);
  await expect(todoTexts(page)).toHaveText(["buy milk"]);
  await expect(newTodo(page)).toHaveValue("");
  await expect(page.getByTestId("remaining")).toHaveText("1 item left");
});

test("trims todo text and ignores blank input", async ({ page }) => {
  await addTodo(page, "   ");
  await expect(todoItems(page)).toHaveCount(0);

  await addTodo(page, "  walk the dog  ");
  await expect(todoTexts(page)).toHaveText(["walk the dog"]);
});

test("adds todos in order", async ({ page }) => {
  for (const text of ["buy milk", "walk the dog", "ship it"]) {
    await addTodo(page, text);
  }

  await expect(todoTexts(page)).toHaveText([
    "buy milk",
    "walk the dog",
    "ship it",
  ]);
  await expect(page.getByTestId("remaining")).toHaveText("3 items left");
});

test("toggles a todo and counts the remaining items", async ({ page }) => {
  await addTodo(page, "buy milk");
  await addTodo(page, "walk the dog");
  const first = todoItems(page).nth(0);

  await first.getByTestId("toggle").click();

  await expect(first).toHaveAttribute("data-done", "true");
  await expect(first.getByTestId("toggle")).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(page.getByTestId("remaining")).toHaveText("1 item left");
  await expect(page.getByTestId("clear-completed")).toBeEnabled();

  await first.getByTestId("toggle").click();

  await expect(first).toHaveAttribute("data-done", "false");
  await expect(page.getByTestId("remaining")).toHaveText("2 items left");
});

test("filters all, active and completed todos", async ({ page }) => {
  await addTodo(page, "buy milk");
  await addTodo(page, "walk the dog");
  await addTodo(page, "ship it");
  await todoItems(page).nth(1).getByTestId("toggle").click();

  await page.getByTestId("filter-active").click();
  await expect(page.getByTestId("filter-active")).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(todoTexts(page)).toHaveText(["buy milk", "ship it"]);

  await page.getByTestId("filter-completed").click();
  await expect(todoTexts(page)).toHaveText(["walk the dog"]);

  await page.getByTestId("filter-all").click();
  await expect(todoItems(page)).toHaveCount(3);
});

test("edits a todo inline and saves it with Enter", async ({ page }) => {
  await addTodo(page, "buy milk");

  await todoItems(page).first().getByTestId("edit").click();
  await expect(page.getByTestId("edit-input")).toHaveValue("buy milk");

  await page.getByTestId("edit-input").fill("buy oat milk");
  await page.getByTestId("edit-input").press("Enter");

  await expect(todoTexts(page)).toHaveText(["buy oat milk"]);
  await expect(page.getByTestId("edit-input")).toHaveCount(0);
});

test("cancels an edit with Escape", async ({ page }) => {
  await addTodo(page, "buy milk");

  await todoItems(page).first().getByTestId("edit").click();
  await page.getByTestId("edit-input").fill("buy oat milk");
  await page.getByTestId("edit-input").press("Escape");

  await expect(todoTexts(page)).toHaveText(["buy milk"]);
  await expect(page.getByTestId("edit-input")).toHaveCount(0);
});

test("deletes a todo", async ({ page }) => {
  await addTodo(page, "buy milk");
  await addTodo(page, "walk the dog");

  await todoItems(page).nth(0).getByTestId("delete").click();

  await expect(todoTexts(page)).toHaveText(["walk the dog"]);
  await expect(page.getByTestId("remaining")).toHaveText("1 item left");
});

test("clears completed todos", async ({ page }) => {
  await addTodo(page, "buy milk");
  await addTodo(page, "walk the dog");
  await addTodo(page, "ship it");
  await todoItems(page).nth(0).getByTestId("toggle").click();
  await todoItems(page).nth(1).getByTestId("toggle").click();

  await page.getByTestId("clear-completed").click();

  await expect(todoTexts(page)).toHaveText(["ship it"]);
  await expect(page.getByTestId("remaining")).toHaveText("1 item left");
  await expect(page.getByTestId("clear-completed")).toBeDisabled();
});

test("keeps todos and their state across a reload", async ({ page }) => {
  await addTodo(page, "buy milk");
  await addTodo(page, "walk the dog");
  await todoItems(page).nth(0).getByTestId("toggle").click();

  await page.reload();

  await expect(todoTexts(page)).toHaveText(["buy milk", "walk the dog"]);
  await expect(todoItems(page).nth(0)).toHaveAttribute("data-done", "true");
  await expect(todoItems(page).nth(1)).toHaveAttribute("data-done", "false");
  await expect(page.getByTestId("remaining")).toHaveText("1 item left");
});
