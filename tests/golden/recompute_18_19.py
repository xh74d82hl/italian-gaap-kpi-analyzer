#!/usr/bin/env python3
"""Recompute the golden values of KPI 18 and 19 for the definitions decided on
24 Dec 2026, independently of the Rust code.

    KPI 18 = (D + E) / PN            n.s. (null) when PN <= 0
    KPI 19 = (D + E) / Totale attivo n.d. (null) when totale attivo == 0

D = Pas.D.entro + Pas.D.oltre (debiti), E = Pas.E (ratei e risconti passivi);
fondi (Pas.B) and TFR (Pas.C) are excluded. To reverse the decision (fondi back
in the numerator) add Pas.B to `numerator` below and rerun.

The previous entries were derived by guessing from the old KPI names (an amount
D - C.IV for 18, D / PN for 19) and described other KPIs.

Usage: python3 tests/golden/recompute_18_19.py [--check]
Works only from the art. 2424 line codes in cases.json; no other expected
value is touched.
"""
import json
import pathlib
import sys

PATH = pathlib.Path(__file__).with_name("cases.json")
EQUITY_LINES = ["Pas.A.I", "Pas.A.II", "Pas.A.III", "Pas.A.IV", "Pas.A.V",
                "Pas.A.VI", "Pas.A.VII", "Pas.A.VIII", "Pas.A.IX", "Pas.A.X"]
ASSET_LINES = ["Att.A", "Att.B.I", "Att.B.II", "Att.B.III", "Att.C.I",
               "Att.C.II.entro", "Att.C.II.oltre", "Att.C.III", "Att.C.IV", "Att.D"]


def amount(inputs, code):
    return inputs.get(code) or 0


def recompute(case):
    inputs = case["inputs"]
    numerator = amount(inputs, "Pas.D.entro") + amount(inputs, "Pas.D.oltre") + amount(inputs, "Pas.E")
    equity = sum(amount(inputs, code) for code in EQUITY_LINES)
    total_assets = sum(amount(inputs, code) for code in ASSET_LINES)
    assert equity == case["totals"]["patrimonio_netto"], case["id"]
    assert total_assets == case["totals"]["totale_attivo"], case["id"]

    kpi_18 = round(numerator / equity, 4) if equity > 0 else None
    kpi_19 = round(numerator / total_assets, 4) if total_assets != 0 else None
    return {
        "18": {
            "value": kpi_18,
            "formula": "(D.entro + D.oltre + E) / PN  [debiti e ratei e risconti passivi; fondi e TFR esclusi]",
            "note": "Rapporto (numero puro), 4 decimali." if kpi_18 is not None
            else "Non significativo: patrimonio netto negativo o nullo. Mostrare 'n.s.'.",
        },
        "19": {
            "value": kpi_19,
            "formula": "(D.entro + D.oltre + E) / Totale attivo  [debiti e ratei e risconti passivi; fondi e TFR esclusi]",
            "note": "Rapporto (numero puro), 4 decimali." if kpi_19 is not None
            else "Indefinito: totale attivo nullo. Mostrare 'n.d.'.",
        },
    }


def main():
    data = json.loads(PATH.read_text(encoding="utf-8"))
    changed = False
    for case in data["cases"]:
        for number, entry in recompute(case).items():
            old = case["expected"][number]
            entry["recomputed"] = "tests/golden/recompute_18_19.py (definizione decisa il 24/12/2026)"
            if old != entry:
                changed = True
                print(f'{case["id"]} KPI {number}: {old.get("value")} -> {entry["value"]}')
            case["expected"][number] = entry
    if "--check" in sys.argv:
        sys.exit(1 if changed else 0)
    if changed:
        PATH.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
