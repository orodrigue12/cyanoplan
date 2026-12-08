// Cyanoplan — recherche locale (aucune requête réseau).
(function () {
  var root = document.body.getAttribute("data-root") || "";
  var input = document.getElementById("search");
  var box = document.getElementById("results");
  var index = window.CYANOPLAN_INDEX || [];
  if (!input || !box) return;
  var norm = function (s) { return s.normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase(); };
  var items = index.map(function (e) { return { e: e, n: norm(e.t + " " + e.k) }; });
  var sel = -1;
  function show() {
    var q = norm(input.value.trim());
    box.innerHTML = "";
    sel = -1;
    if (!q) { box.classList.remove("open"); return; }
    var words = q.split(/\s+/);
    var found = items.filter(function (i) { return words.every(function (w) { return i.n.indexOf(w) >= 0; }); }).slice(0, 30);
    if (!found.length) {
      var p = document.createElement("p");
      p.textContent = box.getAttribute("data-empty");
      box.appendChild(p);
    }
    found.forEach(function (i) {
      var a = document.createElement("a");
      a.href = root + i.e.u;
      a.textContent = i.e.t;
      var k = document.createElement("small");
      k.textContent = i.e.k;
      a.appendChild(k);
      box.appendChild(a);
    });
    box.classList.add("open");
  }
  input.addEventListener("input", show);
  input.addEventListener("keydown", function (ev) {
    var links = box.querySelectorAll("a");
    if (ev.key === "ArrowDown" || ev.key === "ArrowUp") {
      ev.preventDefault();
      if (!links.length) return;
      sel = (sel + (ev.key === "ArrowDown" ? 1 : -1) + links.length) % links.length;
      links.forEach(function (l, i) { l.classList.toggle("sel", i === sel); });
    } else if (ev.key === "Enter" && links.length) {
      window.location.href = (links[sel >= 0 ? sel : 0]).href;
    } else if (ev.key === "Escape") {
      input.value = ""; show();
    }
  });
  document.addEventListener("keydown", function (ev) {
    if (ev.key === "/" && document.activeElement !== input) { ev.preventDefault(); input.focus(); }
  });
  document.addEventListener("click", function (ev) { if (!box.contains(ev.target) && ev.target !== input) box.classList.remove("open"); });
})();
