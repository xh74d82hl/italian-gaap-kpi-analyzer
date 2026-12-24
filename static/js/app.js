// Small page helpers, served by the app itself so that the Content Security
// Policy can forbid inline scripts. The flow select -> input -> results works
// without JavaScript; only "Seleziona tutti", "Deseleziona tutti", the print
// button and the automatic focus on the error summary need it.
(function () {
  'use strict';

  function setAll(checked) {
    document.querySelectorAll('input[name="kpi_keys"]').forEach(function (checkbox) {
      checkbox.checked = checked;
    });
  }

  var selectAll = document.getElementById('select-all');
  if (selectAll) {
    selectAll.addEventListener('click', function () { setAll(true); });
  }
  var deselectAll = document.getElementById('deselect-all');
  if (deselectAll) {
    deselectAll.addEventListener('click', function () { setAll(false); });
  }

  document.querySelectorAll('[data-action="print"]').forEach(function (button) {
    button.addEventListener('click', function () { window.print(); });
  });

  // Move the focus to the error summary so it is the first thing read.
  var summary = document.querySelector('[data-focus-on-load]');
  if (summary) {
    summary.focus();
  }
})();
