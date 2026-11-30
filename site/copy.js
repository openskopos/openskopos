// A Copy button on each code block with a language class (bash, yaml, json,
// rust, js, powershell, markdown, etc.). Skips untagged blocks and plain
// terminal output blocks (class "text"). Without this script, the page still
// shows the code.
(() => {
  for (const pre of document.querySelectorAll("main pre")) {
    if (!pre.className || pre.classList.contains("text")) continue;
    const box = document.createElement("div");
    box.className = "copyable";
    pre.before(box);
    box.append(pre);
    const button = document.createElement("button");
    button.type = "button";
    button.className = "copy";
    button.textContent = "Copy";
    button.addEventListener("click", async () => {
      await navigator.clipboard.writeText(pre.textContent);
      button.textContent = "Copied";
      setTimeout(() => (button.textContent = "Copy"), 1500);
    });
    box.append(button);
  }
})();
