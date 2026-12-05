import { useEffect, useRef, useState } from "react";

const STORAGE_KEY = "tinybrowser-e2e:todos";
const FILTERS = ["all", "active", "completed"];
const EMPTY_MESSAGES = {
  all: "No todos yet. Add one above.",
  active: "No active todos.",
  completed: "No completed todos yet.",
};

function loadTodos() {
  try {
    const stored = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "[]");
    if (!Array.isArray(stored)) return [];
    return stored
      .filter(
        (todo) =>
          todo &&
          typeof todo.id === "number" &&
          typeof todo.text === "string" &&
          todo.text.trim() !== "",
      )
      .map((todo) => ({
        id: todo.id,
        text: todo.text,
        done: todo.done === true,
      }));
  } catch {
    return [];
  }
}

export default function App() {
  const [todos, setTodos] = useState(loadTodos);
  const [draft, setDraft] = useState("");
  const [filter, setFilter] = useState("all");
  const [editingId, setEditingId] = useState(null);
  const [editText, setEditText] = useState("");
  const nextId = useRef(
    Math.max(0, ...todos.map((todo) => todo.id)) + 1,
  );
  const newTodoInput = useRef(null);

  useEffect(() => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
  }, [todos]);

  const remaining = todos.filter((todo) => !todo.done).length;
  const completed = todos.length - remaining;
  const visible = todos.filter(
    (todo) =>
      filter === "all" ||
      (filter === "active" ? !todo.done : todo.done),
  );

  function addTodo() {
    const text = draft.trim();
    if (text === "") return;
    setTodos((current) => [
      ...current,
      { id: nextId.current++, text, done: false },
    ]);
    setDraft("");
    newTodoInput.current?.focus();
  }

  function toggleTodo(id) {
    setTodos((current) =>
      current.map((todo) =>
        todo.id === id ? { ...todo, done: !todo.done } : todo,
      ),
    );
  }

  function deleteTodo(id) {
    setTodos((current) => current.filter((todo) => todo.id !== id));
    if (editingId === id) cancelEdit();
  }

  function startEdit(todo) {
    setEditingId(todo.id);
    setEditText(todo.text);
  }

  function saveEdit() {
    const text = editText.trim();
    if (text !== "") {
      setTodos((current) =>
        current.map((todo) =>
          todo.id === editingId ? { ...todo, text } : todo,
        ),
      );
    }
    setEditingId(null);
    setEditText("");
  }

  function cancelEdit() {
    setEditingId(null);
    setEditText("");
  }

  function clearCompleted() {
    setTodos((current) => current.filter((todo) => !todo.done));
  }

  return (
    <main className="app">
      <header>
        <h1>Todos</h1>
        <p className="remaining" data-testid="remaining">
          {remaining} {remaining === 1 ? "item" : "items"} left
        </p>
      </header>

      <input
        ref={newTodoInput}
        className="new-todo"
        data-testid="new-todo"
        placeholder="What needs to be done?"
        autoFocus
        value={draft}
        onChange={(event) => setDraft(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter") addTodo();
        }}
      />

      <nav>
        <ul className="filters">
          {FILTERS.map((name) => (
            <li key={name}>
              <button
                type="button"
                data-testid={`filter-${name}`}
                aria-pressed={filter === name}
                onClick={() => setFilter(name)}
              >
                {name[0].toUpperCase() + name.slice(1)}
              </button>
            </li>
          ))}
        </ul>
      </nav>

      <ul className="todo-list" data-testid="todo-list">
        {visible.map((todo) => (
          <li
            key={todo.id}
            className="todo"
            data-testid="todo"
            data-done={todo.done ? "true" : "false"}
          >
            <button
              type="button"
              className="toggle"
              data-testid="toggle"
              aria-pressed={todo.done}
              aria-label={`Mark ${todo.text} as ${todo.done ? "active" : "completed"}`}
              onClick={() => toggleTodo(todo.id)}
            >
              {todo.done ? "Undo" : "Done"}
            </button>

            {editingId === todo.id ? (
              <span className="editing">
                <input
                  className="edit-input"
                  data-testid="edit-input"
                  aria-label={`Edit ${todo.text}`}
                  autoFocus
                  value={editText}
                  onChange={(event) => setEditText(event.target.value)}
                  onKeyDown={(event) => {
                    if (event.key === "Enter") saveEdit();
                    else if (event.key === "Escape") cancelEdit();
                  }}
                />
                <button type="button" data-testid="save-edit" onClick={saveEdit}>
                  Save
                </button>
                <button
                  type="button"
                  data-testid="cancel-edit"
                  onClick={cancelEdit}
                >
                  Cancel
                </button>
              </span>
            ) : (
              <span
                className="todo-text"
                data-testid="todo-text"
                onDoubleClick={() => startEdit(todo)}
              >
                {todo.text}
              </span>
            )}

            <button
              type="button"
              data-testid="edit"
              aria-label={`Edit ${todo.text}`}
              onClick={() => startEdit(todo)}
            >
              Edit
            </button>
            <button
              type="button"
              data-testid="delete"
              aria-label={`Delete ${todo.text}`}
              onClick={() => deleteTodo(todo.id)}
            >
              Delete
            </button>
          </li>
        ))}
      </ul>

      {visible.length === 0 && (
        <p className="empty" data-testid="empty">
          {EMPTY_MESSAGES[filter]}
        </p>
      )}

      <footer>
        <button
          type="button"
          className="clear-completed"
          data-testid="clear-completed"
          disabled={completed === 0}
          onClick={clearCompleted}
        >
          Clear completed ({completed})
        </button>
      </footer>
    </main>
  );
}
