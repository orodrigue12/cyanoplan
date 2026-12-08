// Cyanoplan serve — recharge la page quand la conception change.
(function () {
  var current = null;
  function poll() {
    fetch("/__cyanoplan/version", { cache: "no-store" })
      .then(function (r) { return r.text(); })
      .then(function (v) {
        if (current === null) current = v;
        else if (v !== current) { window.location.reload(); return; }
        setTimeout(poll, 700);
      })
      .catch(function () { setTimeout(poll, 2000); });
  }
  poll();
})();
