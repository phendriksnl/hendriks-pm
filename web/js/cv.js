// Filterbare tijdlijn: zonder JavaScript staat alles er gewoon; ?domein=embedded opent direct gefilterd.
const filters = document.querySelector(".filters");
const items = [...document.querySelectorAll(".tijdlijn .item")];
const uitleg = document.querySelector(".filter-uitleg");
const acties = document.querySelector(".cv-acties");
if (acties) acties.hidden = false;

function zet(domein) {
  for (const b of filters.querySelectorAll(".filter")) b.setAttribute("aria-pressed", String(b.dataset.domein === domein));
  let n = 0;
  for (const it of items) {
    const ja = !domein || it.dataset.domeinen.split(" ").includes(domein);
    it.hidden = !ja;
    if (ja) n++;
  }
  const naam = filters.querySelector(`[data-domein="${domein}"]`)?.textContent;
  uitleg.textContent = domein ? `${n} van ${items.length} functies in ${naam}.` : "";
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
