// Klickt das virtuelle Auto und die Handy-Seite des Displays echt durch (Headless-Chrome).
// Aufruf: node tests/auto.mjs [adresse] [bilder-ordner]
import { spawn } from "node:child_process";
import { globSync, writeFileSync } from "node:fs";
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const [url = "http://127.0.0.1:8791/", bilder] = process.argv.slice(2);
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
  const knopf = (id, text) => js(`(()=>{const b=[...document.querySelectorAll('#${id} button')].find(b=>b.textContent===${JSON.stringify(text)});b.id=b.id||'k'+Math.random().toString(36).slice(2);return '#'+b.id})()`);
  const druecke = async (id, text) => klick(await knopf(id, text));
  const gedrueckt = async (id, text) => `document.querySelector('${await knopf(id, text)}').getAttribute('aria-pressed')==='true'`;
  const halte = async (sel, ms) => { const p = await js(`(()=>{const e=document.querySelector('${sel}');e.scrollIntoView({block:'center'});const r=e.getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]})()`);
    await send("Input.dispatchMouseEvent", { type: "mousePressed", x: p[0], y: p[1], button: "left", clickCount: 1 }); await sleep(ms);
    await send("Input.dispatchMouseEvent", { type: "mouseReleased", x: p[0], y: p[1], button: "left", clickCount: 1 }); };
  pruefe("vorne gibt es keine Knöpfe", await js("![...document.querySelectorAll('button')].some(b=>b.offsetParent)"));
  await klick("a[href='#pruefen']");
  await bis("Prüfteil offen", "!!document.querySelector('#neu').offsetParent");
  await klick("#neu");
  await bis("frisch gestartet", "stand.laeuft&&stand.zeit_ms<2500", 20000);
  await js("window.abNr=-1");
  await bis("Motor an, Uhr da", zeigt("LAGE geeicht"));
  await bis("Probefahrt: erster Gang", zeigt("GANG 1"), 20000);
  await sleep(600); await bild("auto-fahrt");
  const von = await js("gemalt"), ab = Date.now(); await sleep(5000);
  const fps = (await js("gemalt") - von) / ((Date.now() - ab) / 1000);
  pruefe("Bild läuft flüssig (mindestens 5 je Sekunde)", fps >= 5, fps.toFixed(1));
  pruefe("keine Warnung", (await js("document.querySelector('#meldung').textContent")) === "", await js("document.querySelector('#meldung').textContent"));
  await klick("#probe");
  await bis("Probefahrt aus", "!stand.auto.probefahrt");
  await halte("#bremse", 3000);
  await bis("steht", "stand.werte.v===0", 15000);
  await merke(); await halte("#gas", 4000);
  await bis("Gas halten: es fährt", "stand.werte.v>20&&stand.auto.gas<.1");
  await druecke("ereig", "Reifen verliert Luft");
  await bis("Reifenwarnung", zeigt("WARNUNG reif2"));
  await sleep(500); await bild("auto-reifen");
  await druecke("ereig", "Reifen verliert Luft");
  await bis("Reifen wieder gut", "!stand.auto.stoerung.reifen");
  await druecke("ereig", "GPS weg");
  await bis("GPS weg", "stand.werte.gps===-1");
  await druecke("ereig", "GPS weg");
  await bis("GPS wieder da", "stand.werte.gps>=0");
  await druecke("ereig", "Kabel ab");
  await bis("Kabel ab", zeigt("KABEL Sensorbox weg"));
  await druecke("ereig", "Kabel ab");
  await bis("Kabel wieder dran", zeigt("KABEL Sensorbox da"));
  await druecke("ereig", "Nacht");
  await bis("Nacht: gedimmt", "stand.werte.licht<50", 15000);
  await druecke("ereig", "Nacht");
  await klick("#probe");
  await bis("Probefahrt wieder an", "stand.auto.probefahrt");
  await sleep(1500);
  // Das WLAN mitzurechnen kostet rund ein Viertel, vorher waren es 85 %.
  pruefe("Tempo mindestens 70 %", (await js("stand.tempo")) >= 0.7, String(await js("stand.tempo")));
  await send("Emulation.setDeviceMetricsOverride", { width: 390, height: 844, deviceScaleFactor: 2, mobile: true });
  await sleep(500);
  pruefe("Handy: nichts läuft seitlich raus", await js("document.documentElement.scrollWidth<=innerWidth"));
  await js("scrollTo(0,0)"); await bild("auto-schmal");
  // Jetzt das Handy im WLAN des Displays, erst im Stand.
  // Weit genug fürs Fahrtenbuch: Unter 300 m gilt als Umparken.
  await js("tun({auto:'runde=60'})"); await js("window.kmAb=stand.auto.km"); await bis("400 m am Stück gefahren", "stand.auto.km>kmAb+.4", 60000);
  await js("tun({auto:'bremse=1'})");
  await bis("Auto steht", "stand.werte.v===0", 20000);
  await send("Page.navigate", { url: url + "handy/" });
  await bis("Handy-Seite zeigt Werte", "typeof w==='object'&&document.querySelector('#v').textContent==='0'");
  for (const [name, width, height] of [["hoch", 393, 740], ["quer", 852, 340], ["quer-safari", 786, 292]]) {
    await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 2, mobile: true }); await sleep(400);
    pruefe(`Handy ${name}: alles passt ohne Schieben`, await js("document.documentElement.scrollWidth<=innerWidth&&[...document.querySelectorAll('#fahrt>*')].every(e=>e.scrollHeight<=e.clientHeight+1&&e.getBoundingClientRect().bottom<=innerHeight+1)"));
    pruefe(`Handy ${name}: nichts überdeckt sich`, await js("(()=>{const r=[...document.querySelectorAll('.kopf>*,dt,dd,.zeile')].filter(e=>e.textContent&&e.offsetParent).map(e=>{const g=document.createRange();g.selectNodeContents(e);return g.getBoundingClientRect()});return r.every((a,i)=>r.every((b,k)=>k<=i||a.right<=b.left+1||b.right<=a.left+1||a.bottom<=b.top+5||b.bottom<=a.top+5))})()"));
    await bild("handy-" + name);
  }
  const gewaehlt = (d) => `document.querySelector('#tag [data-d=${d}]').getAttribute('aria-pressed')==='true'`;
  await klick("#tag [data-d=digital80]"); await bis("Farben am Handy gewechselt", gewaehlt("digital80") + "&&getComputedStyle(document.body).color==='rgb(77, 243, 198)'");
  await klick("#tag [data-d=tabak]"); await bis("und zurück", gewaehlt("tabak"));
  await klick("#f2"); await js("document.querySelector('#f2').value='150'"); await klick("[data-b=tempo] button");
  await bis("Tempogrenze gespeichert", "w.einst.tempo===150&&document.querySelector('#antwort').textContent==='Gespeichert'");
  await klick("#f2"); await js("document.querySelector('#f2').value='9'"); await klick("[data-b=tempo] button");
  await bis("Unsinn abgelehnt", "w.einst.tempo===150&&document.querySelector('#antwort').textContent==='passt nicht'");
  // Zifferblatt und Fahrtenbuch
  const tun = (x) => js(`fetch('../api/tun',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(${JSON.stringify(x)})}).then(()=>1)`);
  await send("Emulation.setDeviceMetricsOverride", { width: 393, height: 740, deviceScaleFactor: 2, mobile: true });
  await klick("#blatt [data-d=klassik]"); await bis("Zifferblatt gewechselt", "w.einst.blatt==='klassik'&&document.querySelector('#blatt [data-d=klassik]').getAttribute('aria-pressed')==='true'");
  await klick("#blatt [data-d=zeiger]"); await bis("und zurück zum Zeiger", "w.einst.blatt==='zeiger'");
  await bis("laufende Fahrt steht oben", "document.querySelector('#fahrten li b')?.textContent.endsWith(' km')&&document.querySelector('#fahrten .wo').textContent.includes('noch offen')");
  await klick("#fahrten .wo button"); await bis("Namensfeld offen", "document.activeElement.id==='ortname'");
  await send("Input.insertText", { text: "Zuhause ß" }); await klick("#fahrten form button");
  await bis("Ort benannt", "document.querySelector('#fahrten .wo button').textContent==='Zuhause ß'");
  await tun({ auto: "parken=900" });
  await sleep(2500); await js("frisch=0");
  await bis("Fahrt nach dem Parken gespeichert", "buch.liste.length===1&&!buch.jetzt&&document.querySelectorAll('#fahrten li').length===1");
  pruefe("Tabelle mit Ort", /;Zuhause ß;/.test(await js("fetch('fahrten.csv').then(r=>r.text())")));
  pruefe("Fahrtenbuch: nichts läuft seitlich raus", await js("document.documentElement.scrollWidth<=innerWidth"));
  await js("document.querySelector('#stellen').scrollIntoView()"); await sleep(200); await bild("handy-fahrtenbuch");
  await klick("#fuehren"); await bis("Fahrtenbuch aus", "w.einst.buch===0&&document.querySelector('#fuehren').textContent.includes('einschalten')");
  await klick("#fuehren"); await bis("Fahrtenbuch wieder an", "w.einst.buch===1");
  await klick("#leeren"); await sleep(600); pruefe("einmal Tippen löscht noch nicht", await js("buch.liste.length===1&&document.querySelector('#leeren').textContent==='Wirklich alle löschen?'"));
  await klick("#leeren"); await bis("zweimal Tippen löscht", "buch.liste.length===0&&document.querySelector('#fahrten').textContent.includes('Noch keine Fahrt')");
  await js("fetch('../api/tun',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({auto:'bremse=0'})}).then(()=>fetch('../api/tun',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({auto:'gas=0.6'})}))");
  await bis("fährt: Einstellungen weg", "w.v>10&&!document.querySelector('#stellen').offsetParent", 15000);
  await js("fetch('../api/tun',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({auto:'probefahrt=1'})})");
  // Kaltstart: Der Chip braucht rund zehn Sekunden, so lange darf das Handy nicht weiß bleiben.
  await js("fetch('../api/tun',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({neu:1})}).then(()=>1)");
  await sleep(300);
  const kalt = Date.now();
  await send("Page.navigate", { url: url + "handy" });
  await bis("Kaltstart: sofort ein Hinweis", "document.title==='W124 startet'", 1500);
  await bild("handy-kalt");
  while (Date.now() - kalt < 40000 && !(await js("typeof w==='object'&&/^\\d+$/.test(document.querySelector('#v').textContent)"))) await sleep(200);
  pruefe("Kaltstart: danach die Handy-Seite", (await js("document.title")) === "W124", `${((Date.now() - kalt) / 1000).toFixed(1)} s`);
  pruefe("keine JS-Fehler", !errs.length, errs.join(" "));
} finally { ch.kill(); }
process.exit(schlecht ? 1 : 0);
