// Klickt den Tischtest auf der Webseite des ESP-Prüfstands echt durch (Headless-Chrome).
// Aufruf: node tests/pruefstand.mjs [adresse] [bilder-ordner]
import { spawn } from "node:child_process";
import { globSync, writeFileSync } from "node:fs";
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const [url = "http://127.0.0.1:8791/tisch/", bilder] = process.argv.slice(2);
const bin = globSync(process.env.HOME + "/.cache/ms-playwright/chromium_headless_shell-*/*/chrome-headless-shell").sort().pop();
const port = 9800 + Math.floor(Math.random() * 100);
const ch = spawn(bin, ["--no-sandbox", `--remote-debugging-port=${port}`, "about:blank"], { stdio: "ignore" });
let schlecht = 0;
try {
  for (let i = 0; i < 80; i++) { try { await fetch(`http://127.0.0.1:${port}/json/version`); break; } catch { await sleep(100); } }
  const t = await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: "PUT" }).then((x) => x.json());
  const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise((r) => (ws.onopen = r));
  let id = 0; const pend = new Map(), errs = [];
  ws.onmessage = (e) => { const m = JSON.parse(e.data); if (pend.has(m.id)) { pend.get(m.id)(m); pend.delete(m.id); }
    if (m.method === "Runtime.exceptionThrown") errs.push(JSON.stringify(m.params.exceptionDetails).slice(0, 300)); };
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; pend.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
  const js = async (x) => (await send("Runtime.evaluate", { expression: x, awaitPromise: true, returnByValue: true })).result.result.value;
  const pruefe = (name, ok, info = "") => { console.log((ok ? "OK    " : "FEHLT ") + name + (info ? "  — " + info : "")); if (!ok) schlecht++; };
  const bis = async (name, x, ms = 12000) => { const a = Date.now(); while (Date.now() - a < ms) { if (await js(x)) return pruefe(name, true, `${((Date.now() - a) / 1000).toFixed(1)} s`); await sleep(100); } pruefe(name, false, await js("document.querySelector('#meldung').textContent+' | '+JSON.stringify((stand.konsole?.display||[]).slice(-3))")); };
  // Nur was nach der letzten Bedienung auf der Konsole steht, zählt.
  const merke = () => js("window.abNr=((stand.konsole?.display||[]).at(-1)||[-1])[0]");
  const klick = async (sel) => { await merke(); const p = await js(`(()=>{const e=document.querySelector(${JSON.stringify(sel)});e.scrollIntoView({block:'center'});const r=e.getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]})()`);
    for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x: p[0], y: p[1], button: "left", clickCount: 1 }); };
  const bild = async (n) => { if (bilder) writeFileSync(`${bilder}/${n}.png`, Buffer.from((await send("Page.captureScreenshot", { format: "png", captureBeyondViewport: true })).result.data, "base64")); };
  const zeigt = (t) => `(stand.konsole?.display||[]).some(z=>z[0]>window.abNr&&z[1].includes(${JSON.stringify(t)}))`;
  await send("Runtime.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: 1200, height: 900, deviceScaleFactor: 1, mobile: false });
  await send("Page.navigate", { url });
  await sleep(300);
  await klick('[data-neu=""]');
  // Erst den frischen Start abwarten, sonst zählt noch der Stand von davor.
  await bis("frisch gestartet", "stand.zeit_ms<2500", 20000);
  await bis("läuft in Echtzeit, Bild da", "stand.laeuft && !document.querySelector('#bild').hidden && stand.zeit_ms>2500 && stand.zeit_ms<20000", 20000);
  pruefe("keine Warnung", (await js("document.querySelector('#meldung').textContent")) === "", await js("document.querySelector('#meldung').textContent"));
  await merke();
  await js("document.querySelector('#r1').focus()");
  for (let i = 0; i < 9; i++) for (const type of ["keyDown", "keyUp"]) await send("Input.dispatchKeyEvent", { type, key: "ArrowRight", code: "ArrowRight", windowsVirtualKeyCode: 39 });
  await bis("Regler 1 verstellt Sensor 1 auf dem Display", zeigt("ZEIGT 0 24.5"));
  await sleep(700); await bild("breit");
  await klick('[data-f=t2] button');
  await bis("Sensor 2 abgezogen", zeigt("VERALTET 1"), 15000);
  pruefe("Seite zeigt „abgezogen“", (await js("document.querySelector('[data-f=t2] output').textContent")) === "abgezogen");
  await sleep(700); await bild("abgezogen");
  await klick('[data-f=t2] button');
  await bis("Sensor 2 wieder da", zeigt("ZEIGT 1 20.0"));
  await klick("#kabel");
  await bis("Kabel getrennt", `document.querySelector('#kabel').textContent==='Verbinden' && ${zeigt("VERALTET 1")}`, 15000);
  await klick("#kabel");
  await bis("Kabel verbunden", zeigt("ZEIGT 0 24.5"));
  await klick('[data-neu="display"]');
  await bis("Display neu gestartet", zeigt("BEREIT"));
  await klick("#test");
  await bis("Alle Tests bestanden", "document.querySelectorAll('#ergebnis li').length===4 && !document.querySelector('#ergebnis .nein')", 60000);
  await send("Emulation.setDeviceMetricsOverride", { width: 390, height: 844, deviceScaleFactor: 2, mobile: true });
  await sleep(500);
  pruefe("Handy: nichts läuft seitlich raus", await js("document.documentElement.scrollWidth<=innerWidth"));
  await js("scrollTo(0,0)"); await bild("handy");
  pruefe("Tempo mindestens 85 %", (await js("stand.tempo")) >= 0.85, String(await js("stand.tempo")));
  pruefe("keine JS-Fehler", !errs.length, errs.join(" "));
} finally { ch.kill(); }
process.exit(schlecht ? 1 : 0);
