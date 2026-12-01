const REFRESH_MS = 30_000;

const STATUS_LABELS = {
  in_pocket: "Loaded",
  unassigned: "Unassigned",
  unknown: "Unknown",
};

function toolLabel(value) {
  const label = value.trim().toUpperCase();
  return label.startsWith("T") ? label : `T${label}`;
}

function escapeAttribute(value) {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

function displayTime(value, locale) {
  if (!value) return "";
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return "";
  return date.toLocaleString(locale, { dateStyle: "medium", timeStyle: "short" });
}

class HaasToolsCard extends HTMLElement {
  #config;
  #hass;
  #interval;
  #request;
  #notice;
  #heading;
  #summary;
  #search;
  #list;
  #dialog;
  #dialogTitle;
  #qr;
  #qrResize;
  #details;
  #inventory;
  #toolsKey;
  #selectedTool;

  constructor() {
    super();
    const shadow = this.attachShadow({ mode: "open" });
    shadow.innerHTML = `
      <style>
        :host {
          display: block;
          --line: var(--divider-color, #d4d9e1);
          --secondary: var(--secondary-text-color, #4d596c);
          --accent: var(--primary-color, #0077a4);
        }
        ha-card {
          display: block;
          color: var(--primary-text-color, #162132);
          background: var(--ha-card-background, var(--card-background-color, #fff));
          border: var(--ha-card-border-width, 1px) solid var(--ha-card-border-color, var(--line));
          border-radius: var(--ha-card-border-radius, 12px);
        }
        .content { padding: 16px; }
        h2, p { margin: 0; }
        h2 { font-size: 1.25rem; font-weight: 600; line-height: 1.3; overflow-wrap: anywhere; }
        .summary, .notice, label, .metadata { color: var(--secondary); }
        .summary, .notice, .metadata { font-size: .875rem; }
        .summary, .notice { margin-top: 4px; }
        .search { margin: 16px 0 8px; }
        label { display: block; font-size: .875rem; margin-bottom: 4px; }
        input, button { font: inherit; color: inherit; }
        input {
          box-sizing: border-box;
          inline-size: 100%;
          min-block-size: 44px;
          padding-inline: 12px;
          font-size: 1rem;
          background: var(--ha-card-background, var(--card-background-color, #fff));
          border: 1px solid var(--line);
          border-radius: 8px;
        }
        input::placeholder { color: var(--secondary); opacity: 1; }
        ul { margin: 0; padding: 0; list-style: none; }
        li + li { border-top: 1px solid var(--line); }
        button { min-block-size: 44px; cursor: pointer; }
        button, dialog { border: 1px solid var(--line); }
        button:focus-visible, input:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
        .tool {
          display: grid;
          grid-template-columns: minmax(0, 1fr) auto;
          align-items: center;
          gap: 12px;
          width: 100%;
          padding: 8px 0;
          text-align: start;
          background: transparent;
          border: none;
        }
        .tool:hover .identifier { text-decoration: underline; }
        .identifier { display: block; font-weight: 700; line-height: 1.3; overflow-wrap: anywhere; }
        .metadata { display: block; margin-top: 2px; overflow-wrap: anywhere; }
        .qr-label { color: var(--accent); font-weight: 600; }
        .event { padding-block: 9px; overflow-wrap: anywhere; }
        .event time { display: block; font-size: .875rem; color: var(--secondary); }
        dialog {
          box-sizing: border-box;
          inline-size: min(100% - 24px, 380px);
          max-block-size: calc(100% - 24px);
          padding: 20px;
          color: var(--primary-text-color, #162132);
          background: var(--ha-card-background, var(--card-background-color, #fff));
          border-radius: var(--ha-card-border-radius, 12px);
          overflow: auto;
        }
        dialog::backdrop { background: rgb(0 0 0 / .58); }
        .dialog-header { display: flex; gap: 12px; justify-content: space-between; align-items: center; }
        .close { padding: 0 12px; border-radius: 8px; background: transparent; }
        .qr-display { width: 100%; text-align: center; margin: 16px 0; }
        ha-markdown {
          display: grid;
          justify-items: center;
          --rgb-primary-text-color: 0, 0, 0;
          --rgb-card-background-color: 255, 255, 255;
        }
        dl { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px 12px; margin: 0; }
        dt { color: var(--secondary); }
        dt, dd { overflow-wrap: anywhere; }
        dd { margin: 0; }
        @media (orientation: landscape) and (max-height: 500px) {
          dialog { inline-size: min(100% - 24px, 568px); }
          .dialog-body {
            display: grid;
            grid-template-columns: minmax(0, 1.25fr) minmax(0, 1fr);
            gap: 20px;
            align-items: start;
            margin-top: 12px;
          }
          .qr-display { margin: 0; }
        }
        [hidden] { display: none !important; }
      </style>
      <ha-card>
        <section class="content" aria-labelledby="heading">
          <h2 id="heading">Tools</h2>
          <p class="summary" hidden></p>
          <p class="notice" role="status">Loading tools…</p>
          <div class="search" hidden>
            <label for="tool-filter">Find a tool</label>
            <input id="tool-filter" type="search" placeholder="Tool or pocket" autocomplete="off">
          </div>
          <ul class="tool-list" aria-label="Tools" hidden></ul>
        </section>
      </ha-card>
      <dialog aria-labelledby="tool-dialog-title">
        <div class="dialog-header">
          <h2 id="tool-dialog-title"></h2>
          <form method="dialog"><button type="submit" class="close" autofocus>Close</button></form>
        </div>
        <div class="dialog-body">
          <div class="qr-display"></div>
          <dl></dl>
        </div>
      </dialog>`;
    this.#heading = shadow.querySelector("#heading");
    this.#summary = shadow.querySelector(".summary");
    this.#notice = shadow.querySelector(".notice");
    this.#search = shadow.querySelector("input");
    this.#list = shadow.querySelector(".tool-list");
    this.#dialog = shadow.querySelector("dialog");
    this.#dialogTitle = shadow.querySelector("#tool-dialog-title");
    this.#qr = shadow.querySelector(".qr-display");
    this.#qrResize = new ResizeObserver(() => this.#fitQr());
    this.#details = shadow.querySelector("dl");
    this.#search.addEventListener("input", () => this.#renderTools());
    this.#dialog.addEventListener("close", () => {
      if (!this.#dialog.open) {
        this.#selectedTool = undefined;
        this.#qrResize.disconnect();
      }
    });
  }

  setConfig(config) {
    if (typeof config.entity !== "string" || !config.entity.includes(".")) {
      throw new Error("Choose a Haas Stats machine entity in the card configuration.");
    }
    this.#config = config;
    const eventsView = config.view === "events";
    this.#heading.textContent = config.title || (eventsView ? "Controller events" : "Tools");
    this.#list.setAttribute("aria-label", eventsView ? "Controller events" : "Tools");
    this.#search.value = "";
    this.#inventory = undefined;
    this.#toolsKey = undefined;
    this.#request = undefined;
    this.#list.replaceChildren();
    this.#dialog.close();
    this.#setNotice("Loading tools…");
    this.#refresh();
  }

  set hass(hass) {
    const entity = this.#config?.entity;
    const previousState = this.#hass?.states[entity]?.state;
    const nextState = hass.states[entity]?.state;
    const firstUpdate = !this.#hass;
    this.#hass = hass;
    if (firstUpdate || previousState !== nextState) this.#refresh();
  }

  connectedCallback() {
    this.#interval = window.setInterval(() => this.#refresh(), REFRESH_MS);
    this.#refresh();
  }

  disconnectedCallback() {
    window.clearInterval(this.#interval);
    this.#request = undefined;
    this.#qrResize.disconnect();
    this.#dialog.close();
  }

  getGridOptions() {
    return { columns: 12, rows: "auto", min_columns: 6 };
  }

  getCardSize() {
    return Math.min(8, 3 + (this.#inventory?.tools.length ?? 0));
  }

  #setNotice(text) {
    this.#notice.textContent = text;
    this.#notice.hidden = !text;
    if (!this.#inventory) {
      this.#summary.hidden = true;
      this.#search.parentElement.hidden = true;
      this.#list.hidden = true;
      this.#dialog.close();
    }
  }

  async #refresh() {
    if (this.#request || !this.#config || !this.#hass || !this.isConnected) return;
    const request = Symbol("tool inventory");
    this.#request = request;
    try {
      const result = await this.#hass.callWS({
        type: "haas_stats/machine_details",
        entity_id: this.#config.entity,
      });
      if (this.#request !== request) return;
      this.#inventory = result.available ? result.tools : undefined;
      if (!result.available) {
        const lastSeen = displayTime(result.last_seen, this.#hass.locale?.language);
        this.#setNotice(lastSeen ? `Machine offline. Last seen ${lastSeen}.` : "Machine offline.");
      } else if (this.#config.view === "events") {
        this.#inventory = undefined;
        this.#renderEvents(result.events);
      } else if (!result.tools) {
        this.#setNotice("The machine has not reported a tool table.");
      } else {
        const toolsKey = JSON.stringify(result.tools);
        if (this.#toolsKey !== toolsKey) this.#renderTools();
        this.#toolsKey = toolsKey;
        return;
      }
      this.#toolsKey = undefined;
    } catch {
      if (this.#request !== request) return;
      this.#inventory = undefined;
      this.#toolsKey = undefined;
      this.#setNotice("Couldn’t load tools. Retrying automatically.");
    } finally {
      if (this.#request === request) this.#request = undefined;
    }
  }

  #renderEvents(report) {
    this.#setNotice("");
    if (!report?.observed_at) {
      this.#setNotice("The machine has not reported an event log.");
      return;
    }
    if (!report.events.length) {
      this.#setNotice("The controller event log is empty.");
      return;
    }
    const rows = [...report.events].reverse().map((event) => {
      const row = document.createElement("li");
      row.className = "event";
      const time = document.createElement("time");
      time.dateTime = event.timestamp;
      time.textContent = displayTime(event.timestamp, this.#hass.locale?.language);
      const message = document.createElement("span");
      message.textContent = event.message;
      row.append(time, message);
      return row;
    });
    this.#list.replaceChildren(...rows);
    this.#list.hidden = false;
  }

  #location(tool) {
    if (tool.state === "active") return this.#inventory.table_kind === "lathe" ? "Active tool" : "In spindle";
    if (tool.pocket == null || tool.pocket < 1) return STATUS_LABELS[tool.state] ?? "Unknown";
    const station = this.#inventory.table_kind === "lathe" ? "Station" : "Pocket";
    return `${station} ${tool.pocket}`;
  }

  #makeToolButton(tool) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "tool";
    const label = toolLabel(tool.tool_id);
    const location = this.#location(tool);
    button.setAttribute("aria-label", `Open ${label} · ${location}`);
    const description = document.createElement("span");
    const identifier = document.createElement("span");
    identifier.className = "identifier";
    identifier.textContent = label;
    const metadata = document.createElement("span");
    metadata.className = "metadata";
    metadata.textContent = tool.tool_type ? `${location} · ${tool.tool_type}` : location;
    const action = document.createElement("span");
    action.className = "qr-label";
    action.textContent = "QR code";
    description.append(identifier, metadata);
    button.append(description, action);
    button.addEventListener("click", () => this.#openTool(tool));
    return button;
  }

  #renderTools() {
    if (!this.#inventory) return;
    const tools = this.#inventory.tools;
    const query = this.#search.value.trim().toLowerCase();
    const filtered = tools.filter((tool) => {
      const label = toolLabel(tool.tool_id);
      const location = this.#location(tool);
      const searchable = [label, tool.tool_id, location, tool.pocket, tool.tool_type];
      return searchable.some((value) => String(value ?? "").toLowerCase().includes(query));
    });
    const count = filtered.length;
    if (count && query) {
      this.#summary.textContent = `${count} of ${tools.length} tools`;
    } else {
      this.#summary.textContent = `${tools.length} ${tools.length === 1 ? "tool" : "tools"}`;
    }
    this.#summary.hidden = !tools.length;
    this.#search.parentElement.hidden = !tools.length;
    this.#list.hidden = !count;
    this.#setNotice(count ? "" : tools.length ? "No matching tools." : "The tool table is empty.");
    const rows = filtered.map((tool) => {
      const row = document.createElement("li");
      row.append(this.#makeToolButton(tool));
      return row;
    });
    this.#list.replaceChildren(...rows);
  }

  async #openTool(tool) {
    const label = toolLabel(tool.tool_id);
    const selection = Symbol(label);
    this.#selectedTool = selection;
    this.#dialogTitle.textContent = label;
    this.#qr.textContent = "Loading QR code…";
    const fields = [{ label: "Location", value: this.#location(tool) }];
    if (tool.tool_type) fields.push({ label: "Type", value: tool.tool_type });
    fields.push(...(tool.details ?? []));
    this.#details.replaceChildren(...fields.flatMap((field) => {
      const name = document.createElement("dt");
      name.textContent = field.label;
      const value = document.createElement("dd");
      value.textContent = field.value;
      return [name, value];
    }));
    this.#dialog.showModal();

    try {
      // Ask Lovelace to load its built-in Markdown card so HA's QR renderer is available.
      if (!customElements.get("ha-markdown")) {
        const helpers = await window.loadCardHelpers();
        helpers.createCardElement({ type: "markdown", content: "QR code" });
        await customElements.whenDefined("ha-markdown");
      }
      if (this.#selectedTool !== selection || !this.#dialog.open) return;
      const markdown = document.createElement("ha-markdown");
      markdown.setAttribute("role", "img");
      markdown.setAttribute("aria-label", `QR code for ${label}`);
      this.#qr.replaceChildren(markdown);
      this.#fitQr();
      this.#qrResize.observe(this.#qr);
    } catch {
      if (this.#selectedTool === selection && this.#dialog.open) {
        this.#qr.textContent = "QR code unavailable.";
      }
    }
  }

  #fitQr() {
    const markdown = this.#qr.firstElementChild;
    if (!this.#dialog.open || markdown?.localName !== "ha-markdown") return;
    const availableWidth = Math.min(
      284,
      Math.floor(this.#qr.getBoundingClientRect().width),
      Math.max(148, window.innerHeight - 116),
    );
    const label = escapeAttribute(this.#dialogTitle.textContent);
    const content = `<ha-qr-code data="${label}" width="${availableWidth}" margin="4" error-correction-level="high"></ha-qr-code>`;
    if (markdown.content !== content) markdown.content = content;
  }
}

if (!customElements.get("haas-tools-card")) {
  customElements.define("haas-tools-card", HaasToolsCard);
  window.customCards ??= [];
  window.customCards.push({
    type: "haas-tools-card",
    name: "Haas tool inventory",
    description: "Machine tools, offsets, scannable tool labels, and the controller event log.",
  });
}
