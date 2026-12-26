import init, { run_uniq } from "./pkg/cli_uniq.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const cmdBadge = document.getElementById("cmdBadge");
const flagC = document.getElementById("flagC");
const flagD = document.getElementById("flagD");
const flagU = document.getElementById("flagU");
const flagI = document.getElementById("flagI");
const inputEl = document.getElementById("inputText");
let ready = false;

function run() {
  if (!ready) return;
  const f = [
    flagC.checked && "c",
    flagD.checked && "d",
    flagU.checked && "u",
    flagI.checked && "i",
  ].filter(Boolean).join("");
  cmdBadge.textContent = f ? `cli-uniq -${f}` : "cli-uniq";
  terminalEl.textContent = run_uniq(inputEl.value, flagC.checked, flagD.checked, flagU.checked, flagI.checked);
}

inputEl.addEventListener("input", run);
for (const el of [flagC, flagD, flagU, flagI]) el.addEventListener("change", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
