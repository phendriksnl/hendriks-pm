// Filterbare tijdlijn & projecten: zonder JavaScript staat alles er gewoon; ?domein=embedded opent direct gefilterd.
const filters = document.querySelector(".filters");
const items = [...document.querySelectorAll(".tijdlijn .item")];
const projecten = [...document.querySelectorAll(".cv-proj-kaart")];
const oplossingen = [...document.querySelectorAll(".oplossing-kaart")];
const uitleg = document.querySelector(".filter-uitleg");
const acties = document.querySelector(".cv-acties");
if (acties) acties.hidden = false;

function filterLijst(lijst, domein) {
  let n = 0;
  for (const el of lijst) {
    const ja = !domein || (el.dataset.domeinen || "").split(" ").includes(domein);
    el.hidden = !ja;
    if (ja) n++;
  }
  return n;
}

function zet(domein) {
  for (const b of filters.querySelectorAll(".filter")) b.setAttribute("aria-pressed", String(b.dataset.domein === domein));
  const nf = filterLijst(items, domein);
  const np = filterLijst(projecten, domein);
  filterLijst(oplossingen, domein);
  const naam = filters.querySelector(`[data-domein="${domein}"]`)?.textContent;
  uitleg.textContent = domein
    ? `${nf} van ${items.length} functies en ${np} van ${projecten.length} projecten in ${naam}.`
    : "";
  const url = new URL(location.href);
  if (domein) url.searchParams.set("domein", domein); else url.searchParams.delete("domein");
  history.replaceState(null, "", url);
}

if (filters) {
  filters.hidden = false;
  filters.addEventListener("click", (e) => {
    const b = e.target.closest(".filter");
    if (b) zet(b.dataset.domein);
  });
  const begin = new URLSearchParams(location.search).get("domein") || "";
  if (begin && filters.querySelector(`[data-domein="${CSS.escape(begin)}"]`)) zet(begin);
}
