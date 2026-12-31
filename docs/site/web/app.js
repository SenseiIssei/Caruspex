// Caruspex Web: read and clear OBD-II trouble codes with an ELM327 adapter,
// in the browser, without installing anything.
//
// The ELM327 session (which command comes next, what the reply means) is
// the Rust crate caruspex-web, compiled to caruspex_web.wasm. This file only
// owns the port and the page:
//   - Web Serial for USB adapters (Chrome and Edge on the desktop),
//   - Web Bluetooth for Bluetooth LE adapters (also Chrome on Android),
//   - the demo car in the wasm core (button "Try the demo car"),
//   - and, for tests, the demo car of the local emu_server (?emu=1).
// Texts and fault code meanings come as small JSON files from the same
// site, one block of codes at a time. Nothing is sent anywhere else.
"use strict";

(function () {
  const $ = (id) => document.getElementById(id);
  const params = new URLSearchParams(location.search);
  const LOG_LINES = 200; // the log keeps the last lines only
  // For the whole texts of the core. Each port has its own: it reads in
  // pieces, and half a character left from one must not end up in another.
  const decoder = new TextDecoder();
  const encoder = new TextEncoder();

  let T = {}; // texts of the active language
  let lang = "en";
  let wasm = null;
  let link = null;
  let busy = false;
  let lastFaults = [];
  const shards = new Map(); // "P04" -> codes of that block
  let table = null; // strings, severity and cost texts of the language

  const t = (key, values) => {
    let s = T[key] || key;
    if (values) for (const k in values) s = s.split("{" + k + "}").join(values[k]);
    return s;
  };

  // --- Texts -------------------------------------------------------------------------

  async function loadLanguage(choice) {
    // Only two lowercase letters go into a path or link, whatever the select holds.
    const code = /^[a-z]{2}$/.test(choice) ? choice : "en";
    const res = await fetch("i18n/" + code + ".json");
    if (!res.ok) throw new Error("no texts for " + code);
    T = await res.json();
    lang = code;
    shards.clear();
    table = null;
    document.documentElement.lang = code;
    document.documentElement.dir = code === "ar" ? "rtl" : "ltr";
    document.title = t("web_title");
    $("title").textContent = t("web_title");
    $("intro").textContent = t("web_intro");
    $("unsupported").textContent = t("web_unsupported");
    $("no-can").textContent = t("web_4runner");
    $("usb").textContent = t("connect_usb");
    $("ble").textContent = t("connect_ble");
    $("demo").textContent = t("demo");
    $("read").textContent = t("read");
    $("clear").textContent = t("clear");
    $("disconnect").textContent = t("disconnect");
    $("log-title").textContent = t("log");
    $("prototype").textContent = t("prototype");
    $("privacy").textContent = t("privacy");
    $("more").textContent = t("more_app");
    $("kofi").textContent = t("kofi");
    $("paypal-link").textContent = t("paypal_link");
    $("kofi-link").textContent = t("kofi_link");
    $("docs").textContent = t("docs");
    $("docs").href = "../" + encodeURIComponent(code) + "/index.html";
    if (lastFaults.length) showFaults(lastFaults);
  }

  async function pickLanguage() {
    const list = await (await fetch("i18n/languages.json")).json();
    const codes = list.map((l) => l[0]);
    const select = $("lang");
    for (const [code, name] of list) {
      const o = document.createElement("option");
      o.value = code;
      o.textContent = name;
      select.appendChild(o);
    }
    let wanted = params.get("lang");
    if (!codes.includes(wanted)) {
      wanted = "en";
      for (const l of navigator.languages || [navigator.language || "en"]) {
        const c = String(l).toLowerCase().split("-")[0];
        if (codes.includes(c)) { wanted = c; break; }
      }
    }
    select.value = wanted;
    select.addEventListener("change", () => loadLanguage(select.value));
    await loadLanguage(wanted);
  }

  // --- Fault code meanings, one block at a time ---------------------------------------

  async function meaning(code) {
    const base = "../dtc-data/" + lang + "/";
    if (!table) table = await (await fetch(base + "strings.json")).json();
    const block = code.slice(0, 3);
    if (!shards.has(block)) {
      const res = await fetch(base + block + ".json");
      shards.set(block, res.ok ? await res.json() : {});
    }
    const row = shards.get(block)[code];
    if (!row) return null;
    const [text, sev, area, advice, causes, checks, cost, flags] = row;
    return {
      text, sev, area: table.strings[area], advice: table.strings[advice],
      causes: causes.map((i) => table.strings[i]), checks: checks.map((i) => table.strings[i]),
      cost: table.cost[cost], severity: table.severity[sev], single: !!(flags & 1), kind: !!(flags & 4), page: !!(flags & 2),
    };
  }

  // --- The wasm core ------------------------------------------------------------------

  async function loadCore() {
    const res = await fetch("caruspex_web.wasm");
    const { instance } = await WebAssembly.instantiateStreaming(res, {});
    wasm = instance.exports;
  }

  function out(len) {
    return decoder.decode(new Uint8Array(wasm.memory.buffer, wasm.cx_out_ptr(), len));
  }

  function feed(reply) {
    const bytes = encoder.encode(reply);
    const ptr = wasm.cx_alloc(bytes.length);
    new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
    wasm.cx_feed(bytes.length);
  }

  // Runs one operation of the core to the end: 0 connect, 1 read, 2 clear.
  async function run(op) {
    wasm.cx_begin(op);
    for (;;) {
      const len = wasm.cx_next();
      if (!len) break;
      const cmd = out(len);
      const timeout = wasm.cx_timeout();
      log("> " + cmd);
      const reply = await link.send(cmd, timeout);
      log(reply.replace(/[\r\n]+/g, " | ").replace(/>\s*$/, "").trim() || "(" + timeout + " ms, nothing)");
      feed(reply);
    }
    return JSON.parse(out(wasm.cx_result()));
  }

  // --- Ports --------------------------------------------------------------------------

  // Collects what the adapter sends until its prompt '>' arrives.
  class PromptReader {
    constructor() { this.text = ""; this.waiter = null; this.decoder = new TextDecoder(); }
    push(bytes) {
      this.text += this.decoder.decode(bytes, { stream: true });
      if (this.waiter && this.text.includes(">")) this.waiter();
    }
    take(timeout) {
      return new Promise((resolve) => {
        const done = () => {
          clearTimeout(timer);
          this.waiter = null;
          const i = this.text.indexOf(">");
          const reply = i >= 0 ? this.text.slice(0, i + 1) : this.text;
          this.text = i >= 0 ? this.text.slice(i + 1) : "";
          resolve(reply);
        };
        const timer = setTimeout(done, timeout);
        if (this.text.includes(">")) done(); else this.waiter = done;
      });
    }
  }

  class SerialLink {
    constructor(port) { this.port = port; this.reader = null; this.prompt = new PromptReader(); }
    async open(baudRate) {
      await this.port.open({ baudRate, bufferSize: 4096 });
      this.writer = this.port.writable.getWriter();
      this.reading = this.readLoop();
    }
    async readLoop() {
      while (this.port.readable) {
        this.reader = this.port.readable.getReader();
        try {
          for (;;) {
            const { value, done } = await this.reader.read();
            if (done) break;
            this.prompt.push(value);
          }
        } catch (e) {
          // a framing error at the wrong baud rate; keep reading
        } finally {
          this.reader.releaseLock();
        }
        if (this.closing) break;
      }
    }
    async send(cmd, timeout) {
      this.prompt.text = "";
      await this.writer.write(encoder.encode(cmd + "\r"));
      return this.prompt.take(timeout);
    }
    async close() {
      this.closing = true;
      try { await this.reader?.cancel(); } catch (e) { /* already gone */ }
      try { this.writer.releaseLock(); } catch (e) { /* already gone */ }
      await this.reading;
      try { await this.port.close(); } catch (e) { /* already closed */ }
    }
  }

  // Known GATT services of BLE OBD adapters: [service, notify, write],
  // the same list as caruspex-link (ble_profile.rs).
  const base16 = (x) => "0000" + x + "-0000-1000-8000-00805f9b34fb";
  const BLE_PROFILES = [
    [base16("fff0"), base16("fff1"), base16("fff2")],
    [base16("18f0"), base16("2af0"), base16("2af1")],
    [base16("ffe0"), base16("ffe1"), base16("ffe1")],
    ["e7810a71-73ae-499d-8c15-faa9aef0c3f2", "bef8d6c9-9c21-4c9e-b632-bd58c1009f9f", "bef8d6c9-9c21-4c9e-b632-bd58c1009f9f"],
    ["6e400001-b5a3-f393-e0a9-e50e24dcca9e", "6e400003-b5a3-f393-e0a9-e50e24dcca9e", "6e400002-b5a3-f393-e0a9-e50e24dcca9e"],
  ];

  class BleLink {
    constructor(device) { this.device = device; this.prompt = new PromptReader(); }
    async open() {
      const server = await this.device.gatt.connect();
      for (const [svc, notify, write] of BLE_PROFILES) {
        let service;
        try { service = await server.getPrimaryService(svc); } catch (e) { continue; }
        this.rx = await service.getCharacteristic(notify);
        this.tx = await service.getCharacteristic(write);
        this.onValue = (e) => this.prompt.push(e.target.value);
        this.rx.addEventListener("characteristicvaluechanged", this.onValue);
        await this.rx.startNotifications();
        return;
      }
      this.device.gatt.disconnect();
      throw new Error("no known OBD service");
    }
    async send(cmd, timeout) {
      this.prompt.text = "";
      const bytes = encoder.encode(cmd + "\r");
      // 20 bytes is the smallest packet every adapter takes.
      for (let i = 0; i < bytes.length; i += 20) {
        const part = bytes.slice(i, i + 20);
        if (this.tx.properties.writeWithoutResponse) await this.tx.writeValueWithoutResponse(part);
        else await this.tx.writeValue(part);
      }
      return this.prompt.take(timeout);
    }
    async close() {
      try { this.rx.removeEventListener("characteristicvaluechanged", this.onValue); } catch (e) { /* gone */ }
      if (this.device.gatt.connected) this.device.gatt.disconnect();
    }
  }

  // Test only: the demo car of `cargo run -p caruspex-web --example emu_server`.
  class EmuLink {
    async open() { await fetch("/emu/reset", { method: "POST" }); }
    async send(cmd, timeout) {
      const ctl = new AbortController();
      const timer = setTimeout(() => ctl.abort(), timeout);
      try {
        const res = await fetch("/emu", { method: "POST", body: cmd + "\r", signal: ctl.signal });
        return await res.text();
      } catch (e) {
        return "";
      } finally {
        clearTimeout(timer);
      }
    }
    async close() {}
  }

  // The demo car inside the wasm core (crates/caruspex-web/src/demo.rs): no
  // adapter, no server, nothing leaves the page. Works in every browser.
  class DemoLink {
    async open() { wasm.cx_demo_reset(); }
    async send(cmd) {
      const bytes = encoder.encode(cmd + "\r");
      const ptr = wasm.cx_alloc(bytes.length);
      new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
      const reply = out(wasm.cx_demo(bytes.length));
      // A real adapter takes a moment per command; the demo too, so the log can be followed.
      await new Promise((r) => setTimeout(r, 40));
      return reply;
    }
    async close() {}
  }

  // --- Page ---------------------------------------------------------------------------

  function log(line) {
    const pre = $("log");
    const lines = pre.textContent ? pre.textContent.split("\n") : [];
    lines.push(line);
    pre.textContent = lines.slice(-LOG_LINES).join("\n");
  }

  function status(text) { $("status").textContent = text; }

  function setBusy(on) {
    busy = on;
    for (const id of ["usb", "ble", "demo", "read", "clear", "disconnect"]) $(id).disabled = on;
  }

  function errorText(error) {
    if (error === "no_adapter") return t("no_adapter");
    // "no_car" and "bus": the adapter answers, the car does not (properly).
    return t("no_car");
  }

  function unitName(f) {
    if (f.unit === 1) return t("L:Engine");
    if (f.unit === 2) return t("L:Gearbox");
    return t("ecu_other", { addr: f.ecu });
  }

  const KINDS = ["L:stored", "L:intermittent", "L:permanent"];

  // Counts the lists: the meanings load one after the other, and an older list
  // must not go on writing below a newer one, or after disconnecting.
  let listTurn = 0;

  function dropFaults() {
    listTurn++;
    lastFaults = [];
    $("faults").textContent = "";
  }

  async function showFaults(faults) {
    const turn = ++listTurn;
    lastFaults = faults;
    const list = $("faults");
    list.textContent = "";
    for (const f of faults) {
      const li = document.createElement("li");
      const head = document.createElement("div");
      head.className = "head";
      const code = document.createElement("span");
      code.className = "code";
      code.textContent = f.code;
      const what = document.createElement("span");
      what.className = "what";
      head.append(code, what);
      const meta = document.createElement("div");
      meta.className = "muted";
      meta.textContent = t(KINDS[f.kind]) + " · " + unitName(f);
      li.append(head, meta);
      list.appendChild(li);
      const m = await meaning(f.code).catch(() => null);
      if (turn !== listTurn) return;
      if (!m) {
        what.textContent = t("not_found");
        continue;
      }
      what.textContent = m.text;
      const sev = document.createElement("div");
      sev.className = "sev sev" + m.sev;
      sev.textContent = t("urgency") + ": " + m.severity;
      const advice = document.createElement("p");
      advice.textContent = m.advice;
      li.append(sev, advice);
      if (m.causes.length) {
        const head = document.createElement("p");
        head.textContent = table.causes + ":";
        const list = document.createElement("ul");
        for (const cause of m.causes) {
          const item = document.createElement("li");
          item.textContent = cause;
          list.append(item);
        }
        li.append(head, list);
      }
      if (m.kind) {
        const note = document.createElement("p");
        note.className = "muted";
        note.textContent = table.causesNote;
        li.append(note);
      }
      if (m.single) {
        const note = document.createElement("p");
        note.className = "muted";
        note.textContent = table.oneSource;
        li.append(note);
      }
      if (m.page) {
        const a = document.createElement("a");
        a.href = "../" + encodeURIComponent(lang) + "/dtc/" + encodeURIComponent(f.code) + ".html";
        a.textContent = t("details", { code: f.code });
        li.append(a);
      }
    }
  }

  function showResult(r) {
    const stored = r.faults.filter((f) => f.kind !== 2).length;
    const mil = r.ecus.some((e) => e.mil);
    const lamp = $("lamp");
    lamp.hidden = r.ecus.length === 0;
    lamp.textContent = mil ? t("mil_on") : t("mil_off");
    lamp.className = mil ? "lamp on" : "lamp";
    status(r.faults.length ? t("faults_found", { n: r.faults.length }) : t("L:No faults stored."));
    showFaults(r.faults);
    return stored;
  }

  async function connect(make) {
    if (busy) return;
    setBusy(true);
    dropFaults();
    status(t("connecting"));
    try {
      const candidates = await make();
      let result = null;
      for (const open of candidates) {
        link = await open();
        result = await run(0);
        if (result.error !== "no_adapter") break;
        await link.close();
        link = null;
      }
      if (!link || result.error) {
        status(result ? errorText(result.error) : t("no_adapter"));
        if (link) { await link.close(); link = null; }
        return;
      }
      $("connect-actions").hidden = true;
      $("car-actions").hidden = false;
      const volt = result.voltage ? ", " + t("L:Battery voltage") + " " + result.voltage : "";
      const info = $("link-info");
      const demo = link instanceof DemoLink ? t("demo_connected") + " " : "";
      info.textContent = demo + t("connected", { adapter: result.version, protocol: result.protocolName || "OBD-II" }) + volt;
      info.hidden = false;
      await read(true);
    } catch (e) {
      // The person closed the chooser, or the port went away.
      await disconnect();
      if (e && e.name !== "NotFoundError") status(String(e.message || e));
    } finally {
      setBusy(false);
    }
  }

  async function read(inside) {
    if (busy && !inside) return;
    if (!inside) setBusy(true);
    status(t("reading"));
    try {
      const r = await run(1);
      if (r.error) status(errorText(r.error));
      else showResult(r);
    } catch (e) {
      if (inside) throw e;
      await lost();
    } finally {
      if (!inside) setBusy(false);
    }
  }

  async function clear() {
    if (busy || !confirm(t("clear_confirm"))) return;
    setBusy(true);
    try {
      const r = await run(2);
      if (r.error) { status(errorText(r.error)); return; }
      showResult(r);
      status(r.cleared ? t("cleared") : t("clear_failed"));
    } catch (e) {
      await lost();
    } finally {
      setBusy(false);
    }
  }

  // The adapter was pulled out or is out of reach.
  async function lost() {
    await disconnect();
    status(t("no_adapter"));
  }

  async function disconnect() {
    if (link) try { await link.close(); } catch (e) { /* already gone */ }
    link = null;
    $("connect-actions").hidden = false;
    $("car-actions").hidden = true;
    $("lamp").hidden = true;
    $("link-info").hidden = true;
    dropFaults();
    status("");
  }

  // Baud rates an ELM327 over USB is found at, most common first.
  const BAUDS = [38400, 115200, 9600, 230400, 500000];

  async function start() {
    await pickLanguage();
    await loadCore();
    const emu = params.get("emu") === "1";
    const serial = "serial" in navigator;
    const ble = "bluetooth" in navigator;
    $("usb").hidden = !serial && !emu;
    $("ble").hidden = !ble || emu;
    $("unsupported").hidden = serial || ble || emu;
    $("usb").addEventListener("click", () =>
      connect(async () => {
        if (emu) return [async () => { const l = new EmuLink(); await l.open(); return l; }];
        const port = await navigator.serial.requestPort();
        return BAUDS.map((baud) => async () => { const l = new SerialLink(port); await l.open(baud); return l; });
      }),
    );
    $("ble").addEventListener("click", () =>
      connect(async () => {
        const device = await navigator.bluetooth.requestDevice({
          acceptAllDevices: true,
          optionalServices: BLE_PROFILES.map((p) => p[0]),
        });
        return [async () => { const l = new BleLink(device); await l.open(); return l; }];
      }),
    );
    $("demo").addEventListener("click", () =>
      connect(async () => [async () => { const l = new DemoLink(); await l.open(); return l; }]),
    );
    $("read").addEventListener("click", () => read(false));
    $("clear").addEventListener("click", clear);
    $("disconnect").addEventListener("click", disconnect);
    // For tests and the size measurement in docs/WEB-PLAN.md.
    window.__caruspex = { memory: () => wasm.memory.buffer.byteLength, faults: () => lastFaults };
  }

  start().catch((e) => status(String(e.message || e)));
})();
