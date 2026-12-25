(() => {
  "use strict";
  const REPO = "danny19862025/still-clock";
  // Pages in language folders share this script, so image paths start from it.
  const ASSETS = new URL(".", document.currentScript.src).href;
  const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const pad = n => String(n).padStart(2, "0");

  /* ---------- Live clocks ---------- */
  // The clock faces show text the way the app renders it (uppercase weekdays and months).
  const WD = ["SUNDAY", "MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY"];
  const MO = ["JANUARY", "FEBRUARY", "MARCH", "APRIL", "MAY", "JUNE", "JULY", "AUGUST", "SEPTEMBER", "OCTOBER", "NOVEMBER", "DECEMBER"];
  const set = (sel, v) => $$(sel).forEach(el => { if (el.textContent !== v) el.textContent = v; });
  const flipTiles = $$(".tile[data-d]");
  const minuteLine = $("#minuteLine");
  const fill = $("[data-progress]");

  function tick() {
    const d = new Date();
    const h = d.getHours(), m = d.getMinutes(), s = d.getSeconds();
    const H = pad(h), M = pad(m), S = pad(s);
    const wd = WD[d.getDay()], mo = MO[d.getMonth()];
    set("#navTime", `${H}:${M}:${S}`);
    set("[data-h]", H); set("[data-m]", M); set("[data-s]", S);
    set("[data-wd-short]", wd.slice(0, 3));
    set("[data-wd-long]", wd);
    set("[data-iso]", `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`);
    set("[data-dm]", `${pad(d.getDate())} ${mo.slice(0, 3)}`);
    set("[data-long-date]", `${mo} ${pad(d.getDate())}, ${d.getFullYear()}`);
    set("[data-hm12]", `${(h % 12) || 12}:${M} ${h < 12 ? "AM" : "PM"}`);
    set("[data-hms]", `${H}:${M}:${S}`);
    set("[data-term-date]", `${wd.toLowerCase()} ${pad(d.getDate())} ${mo.toLowerCase()} ${d.getFullYear()}`);

    // Signature: the header hairline and the Neon bar fill with the current minute.
    const minute = (s + d.getMilliseconds() / 1000) / 60;
    if (minuteLine) minuteLine.style.transform = `scaleX(${minute.toFixed(4)})`;
    if (fill) fill.style.width = (minute * 100).toFixed(2) + "%";

    const digits = H + M;
    flipTiles.forEach((t, i) => {
      if (t.textContent !== digits[i]) {
        t.textContent = digits[i];
        if (!reduced) { t.classList.remove("flip"); void t.offsetWidth; t.classList.add("flip"); }
      }
    });
  }
  tick();
  setInterval(tick, 250);

  /* ---------- Tabs ---------- */
  function initSeg(seg, onSelect) {
    const buttons = $$("button", seg);
    const select = (btn, user) => {
      buttons.forEach(b => b.setAttribute("aria-selected", String(b === btn)));
      onSelect(btn, user);
    };
    buttons.forEach(b => b.addEventListener("click", () => select(b, true)));
    return { select, buttons };
  }

  const faceMeta = {
    neon: tr("Neon · transparent · glow"),
    flip: tr("Flip · solid · tiles"),
    spaced: tr("Spaced · transparent · soft glow"),
    terminal: tr("Terminal · CRT panel · scanlines"),
  };
  let autoCycle = !reduced;
  const faceSeg = initSeg($(".preview .seg"), (btn, user) => {
    if (user) autoCycle = false;
    const f = btn.dataset.face;
    $$(".face").forEach(el => el.classList.toggle("active", el.dataset.face === f));
    $("#faceMeta").textContent = faceMeta[f];
  });
  // Shows the other faces until the visitor picks one.
  setInterval(() => {
    if (!autoCycle || document.hidden) return;
    const b = faceSeg.buttons, i = b.findIndex(x => x.getAttribute("aria-selected") === "true");
    faceSeg.select(b[(i + 1) % b.length], false);
  }, 6000);

  const previewEl = $(".preview");
  $("#weatherToggle").addEventListener("click", e => {
    const on = previewEl.classList.toggle("has-weather");
    e.currentTarget.setAttribute("aria-pressed", String(on));
  });

  const shotMeta = {
    theme: {
      src: ASSETS + "images/settings-v2.8.png", width: 1350, height: 1170,
      title: tr("Theme page, with Poster, a week calendar and weather"),
      name: tr("Still settings: Poster, calendar and weather"),
      alt: tr("Still settings window showing Poster layout with Week calendar and Sydney weather in the live preview beside all six settings pages"),
    },
    weather: {
      src: ASSETS + "images/settings-weather.png", width: 1350, height: 1170,
      title: tr("Weather page, with place search and options"),
      name: tr("Still settings: Weather page"),
      alt: tr("Still settings window on the Weather page with Open-Meteo location search, location name, sunrise and sunset, tonight summary, and placement options"),
    },
  };
  initSeg($("#shotSeg"), btn => {
    const m = shotMeta[btn.dataset.shot], img = $("#settingsShotImg"), fig = $("#settingsShot");
    img.src = m.src; img.width = m.width; img.height = m.height; img.alt = m.alt;
    $("#shotTitle").textContent = m.title;
    fig.dataset.img = m.src; fig.dataset.name = m.name;
  });

  initSeg($(".install .seg"), btn => {
    $$(".os-panel").forEach(p => p.classList.toggle("active", p.dataset.os === btn.dataset.os));
  });

  /* ---------- Gallery ---------- */
  const presets = [
    ["neon", "Neon", tr("Thin digits, a sweeping seconds bar, a blinking colon and an ISO date.")],
    ["flip", "Flip", tr("A charcoal split-flap clock. Each digit on its own tile with hinge tabs. The default.")],
    ["flip-light", "Flip Light", tr("The split-flap layout in warm white.")],
    ["spaced", "Spaced", tr("A wide, letter-spaced weekday, full date and time between two rules.")],
    ["poster", "Poster", tr("A huge day number with the bold month running across it.")],
    ["signature", "Signature", tr("A tall day number with a handwritten blue weekday sweeping across.")],
    ["midnight", "Midnight", tr("A big see-through condensed time with a white handwritten weekday.")],
    ["arc", "Arc", tr("Hours stacked over minutes, with a teal arc and the date beneath.")],
    ["split", "Split", tr("A flat translucent panel with a bold red hour and raised seconds.")],
    ["neon-poster", "Neon Poster", tr("The Poster layout in magenta.")],
    ["hud", "HUD", tr("A dark card with corner brackets and segmented seconds.")],
    ["holo", "Holo", tr("White digits in a lilac-outlined card.")],
    ["terminal", "Terminal", tr("Soft green monospace on a solid dark panel.")],
  ];
  $("#gallery").innerHTML = presets.map(([id, name, desc]) => `
    <figure class="card" tabindex="0" data-img="${ASSETS}images/preset-${id}.png" data-name="${name}">
      <div class="card-img"><img src="${ASSETS}images/preset-${id}.png" alt="${tr("{name} preset").replace("{name}", name)}" loading="lazy"></div>
      <figcaption class="card-body"><div class="card-name">${name}</div><div class="card-desc">${desc}</div></figcaption>
    </figure>`).join("");

  /* ---------- Lightbox ---------- */
  const lb = $("#lightbox");
  const openLb = (src, name) => {
    $("#lbImg").src = src; $("#lbImg").alt = name;
    $("#lbCap").textContent = name;
    lb.showModal();
  };
  document.addEventListener("click", e => {
    const c = e.target.closest("#gallery .card, .weather-card");
    if (c) { openLb(c.dataset.img, c.dataset.name); return; }
    if (e.target.closest("#shotZoom")) { const fig = $("#settingsShot"); openLb(fig.dataset.img, fig.dataset.name); }
  });
  document.addEventListener("keydown", e => {
    const c = e.target.closest && e.target.closest("#gallery .card, .weather-card");
    if (c && (e.key === "Enter" || e.key === " ")) { e.preventDefault(); openLb(c.dataset.img, c.dataset.name); }
  });
  $("#lbClose").addEventListener("click", () => lb.close());
  lb.addEventListener("click", e => { if (e.target === lb) lb.close(); });

  /* ---------- Current section in the nav ---------- */
  const links = $$(".nav-links a[href^='#']");
  const sections = links.map(a => $(a.getAttribute("href")));
  let ticking = false;
  addEventListener("scroll", () => {
    if (ticking) return;
    ticking = true;
    requestAnimationFrame(() => {
      let current = -1;
      sections.forEach((s, i) => { if (s && s.getBoundingClientRect().top < innerHeight * 0.4) current = i; });
      links.forEach((a, i) => a.classList.toggle("active", i === current));
      ticking = false;
    });
  }, { passive: true });

  /* ---------- OS-aware downloads ---------- */
  const ua = navigator.userAgent;
  const msBtn = $("#msDownload");
  if (/Macintosh|Mac OS X/i.test(ua) && !/iPhone|iPad|iPod/i.test(ua)) {
    const macBtn = $("#macDownload");
    if (msBtn && macBtn) {
      msBtn.classList.replace("btn-primary", "btn-ghost");
      macBtn.classList.replace("btn-ghost", "btn-primary");
    }
    const macTab = $(".install .seg button[data-os='macos']");
    macTab && macTab.click();
  } else if (/Linux/i.test(ua) && !/Android/i.test(ua)) {
    const linuxBtn = $("#linuxDownload");
    if (msBtn && linuxBtn) {
      msBtn.classList.replace("btn-primary", "btn-ghost");
      linuxBtn.classList.replace("btn-ghost", "btn-primary");
    }
    const linuxTab = $(".install .seg button[data-os='linux']");
    linuxTab && linuxTab.click();
  }

  /* ---------- Latest version from GitHub ---------- */
  fetch(`https://api.github.com/repos/${REPO}/releases/latest`, { headers: { Accept: "application/vnd.github+json" } })
    .then(r => r.ok ? r.json() : null)
    .then(j => { if (j && j.tag_name) $("#versionTag").textContent = "Still " + j.tag_name.replace(/^v/, ""); })
    .catch(() => {});

  /* ---------- Copy buttons ---------- */
  $$(".copy").forEach(b => b.addEventListener("click", async () => {
    try { await navigator.clipboard.writeText(b.dataset.copy); b.textContent = tr("Copied"); }
    catch { b.textContent = tr("Select and copy"); }
    setTimeout(() => { b.textContent = tr("Copy"); }, 1600);
  }));
})();
