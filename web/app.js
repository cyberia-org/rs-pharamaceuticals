const FALLBACK = [
  { id: 1, name: "Prescription Dispensing", category: "Prescription", note: "Branded and generic prescription medicines verified by licensed pharmacists." },
  { id: 2, name: "Chronic Care Refills", category: "Prescription", note: "Diabetes, cardiac, thyroid, and respiratory maintenance refills." },
  { id: 3, name: "OTC & Fever / Pain Relief", category: "OTC & Wellness", note: "Over-the-counter analgesics, antacids, ORS, and seasonal care." },
  { id: 4, name: "Vitamins & Nutrition", category: "OTC & Wellness", note: "Daily multivitamins, calcium, protein, and hydration supplements." },
  { id: 5, name: "BP & Glucometer Supplies", category: "Diagnostics & Care", note: "Blood glucose test strips, lancets, digital thermometers, and BP cuffs." },
  { id: 6, name: "First-Aid & Surgical Dressings", category: "Diagnostics & Care", note: "Sterile gauze, antiseptic solutions, bandages, and wound care kits." },
];

let wasm = null;
try {
  wasm = await import("./pkg/pharma_wasm.js");
  await wasm.default();
} catch (e) {
  console.info("WASM unavailable, using fallback", e.message);
  wasm = null;
}

const getServices = (c) =>
  wasm
    ? JSON.parse(wasm.services_json(c))
    : FALLBACK.filter((s) => c === "All" || s.category === c);

const getCount = (ids) =>
  wasm
    ? wasm.checklist_count(ids.join(","))
    : new Set(ids.filter((id) => FALLBACK.some((s) => s.id === id))).size;

const cats = ["All", "Prescription", "OTC & Wellness", "Diagnostics & Care"];
let cur = "All";
let picks = [];
const tabs = document.getElementById("tabs");
const list = document.getElementById("items");
const cnt = document.getElementById("count");

function upd() {
  if (cnt) cnt.textContent = String(getCount(picks));
}

function render() {
  if (!tabs || !list) return;
  tabs.replaceChildren(
    ...cats.map((c) => {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = c;
      b.setAttribute("role", "tab");
      b.setAttribute("aria-selected", String(c === cur));
      b.onclick = () => {
        cur = c;
        render();
      };
      return b;
    })
  );
  list.replaceChildren(
    ...getServices(cur).map((s) => {
      const li = document.createElement("li");
      const info = document.createElement("div");
      info.className = "item-info";
      const title = document.createElement("strong");
      title.textContent = s.name;
      const meta = document.createElement("span");
      meta.className = "item-meta";
      meta.textContent = `${s.category} · ${s.note}`;
      info.append(title, meta);
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = "Add to Checklist";
      b.onclick = () => {
        picks.push(s.id);
        upd();
      };
      li.append(info, b);
      return li;
    })
  );
  upd();
}

const clearBtn = document.getElementById("clear");
if (clearBtn) {
  clearBtn.onclick = () => {
    picks = [];
    upd();
  };
}
render();
