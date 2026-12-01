import { mountAppShell } from "./app-kit.js";

const header = document.getElementById("app-header");
const footer = document.getElementById("app-footer");
const status = document.getElementById("connection-status");
const { version, enrolled } = document.body.dataset;

const shell = mountAppShell({
  name: "Haas Stats",
  header,
  footer,
  homeUrl: "./setup",
  sourceUrl: "https://github.com/KittyCAD/haas-stats",
  version,
});
if (enrolled === "0") {
  status.textContent = "No machines enrolled";
  shell.setStatus("Ready for setup");
} else {
  shell.setStatus("Collector running", "ok");
}
