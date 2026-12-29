// Kombi oben: ein Film je Zifferblatt, alle vier zeigen dieselbe Fahrt.
// film/tempo.json hält das Tempo in km/h, fünf Werte je Sekunde.
const film = document.getElementById('film');
const nadel = document.getElementById('nadel');
const halt = document.getElementById('halt');
const knoepfe = [...document.querySelectorAll('[data-blatt]')];
const ruhig = matchMedia('(prefers-reduced-motion: reduce)').matches;
let tempo = [0];
let gewollt = !ruhig;
let sichtbar = true;

// Skala: 260 km/h auf 256 Grad
function stelleNadel() {
  const i = Math.min(film.currentTime * 5, tempo.length - 1);
  const a = tempo[Math.floor(i)];
  const b = tempo[Math.min(Math.floor(i) + 1, tempo.length - 1)];
  nadel.style.transform = `rotate(${((a + (b - a) * (i % 1)) * 256 / 260).toFixed(2)}deg)`;
}

function bild() {
  stelleNadel();
  if (!film.paused) requestAnimationFrame(bild);
}

function zeigeKnopf() {
  halt.classList.toggle('steht', film.paused);
  halt.querySelector('span').textContent = film.paused ? 'Fahren' : 'Anhalten';
  halt.setAttribute('aria-label', film.paused ? 'Fahrt abspielen' : 'Fahrt anhalten');
}

function abgleichen() {
  if (gewollt && sichtbar) film.play().catch(zeigeKnopf);
  else film.pause();
}

film.addEventListener('play', () => { zeigeKnopf(); requestAnimationFrame(bild); });
film.addEventListener('pause', zeigeKnopf);
film.addEventListener('seeked', stelleNadel);

halt.addEventListener('click', () => {
  gewollt = film.paused;
  abgleichen();
});

for (const k of knoepfe) {
  k.addEventListener('click', () => {
    if (k.getAttribute('aria-pressed') === 'true') return;
    for (const x of knoepfe) x.setAttribute('aria-pressed', String(x === k));
    const zeit = film.currentTime;
    film.poster = '';
    film.src = `film/${k.dataset.blatt}.mp4`;
    film.addEventListener('loadedmetadata', () => { film.currentTime = zeit; abgleichen(); }, { once: true });
    film.load();
  });
}

new IntersectionObserver(([e]) => { sichtbar = e.isIntersecting; abgleichen(); }).observe(document.getElementById('kombi'));

fetch('film/tempo.json').then((r) => r.json()).then((t) => {
  tempo = t;
  // Wer keine Bewegung will, sieht ein Standbild aus der Fahrt statt eines leeren Anfangs
  if (ruhig) film.currentTime = 16;
  stelleNadel();
});
zeigeKnopf();
