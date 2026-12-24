# Casi golden KPI — calcoli passo per passo

Generati e ricalcolati in modo indipendente dal codice dell'applicazione (che non e' stato letto).
Formule: `docs/kpi/definitions.md`. Versione machine-readable: `tests/golden/cases.json`.
Ogni valore e' stato calcolato due volte con frazioni esatte: (1) formula diretta sui codici di voce,
(2) percorso indipendente basato sulle identita' dello stato patrimoniale riclassificato
(es. KPI 5 = 1 - PN/Totale attivo; KPI 6 = PN + passivita' consolidate - attivo fisso; KPI 12 = 1 + KPI 4;
KPI 16 = (Totale attivo - PC) / AF). Le due serie coincidono in tutti i casi (assert nello script di
generazione); i casi a, b, c, d sono stati inoltre verificati a mano. Importi in euro, dati sintetici,
nomi di fantasia.

> **Aggiornamento 24/12/2026 — KPI 18 e 19.** Le voci «18» e «19» erano state derivate dal solo nome
> (importo `D − C.IV` e rapporto `D / PN`) e descrivevano KPI diversi da quelli decisi. In
> `tests/golden/cases.json` sono state ricalcolate, in modo indipendente dal codice Rust, dallo script
> `tests/golden/recompute_18_19.py` a partire dai codici di voce: **KPI 18 = (D.entro + D.oltre + E) / PN**
> (null se PN ≤ 0), **KPI 19 = (D.entro + D.oltre + E) / Totale attivo**. Nuovi valori: a 1,2176 e 0,4964;
> b null e 1,0785; c 0,5 e 0,3333; d 1,9444 e 0,5738; e null e 1,0. Coincidono con le alternative
> «(D + E) / PN» e «(D + E) / totale attivo» gia' riportate dal derivatore. Le righe 18 e 19 delle tabelle
> dei singoli casi qui sotto riportano i passaggi della definizione decisa (numeri di
> `tests/golden/recompute_18_19.py`); le letture precedenti restano solo tra le «alternative considerate».
> Nessun altro valore atteso e' stato modificato.
>
> **Stato dei test** (`src/app_logic/golden_tests.rs`): 92 valori su 95 sono riprodotti dal codice. I 3 che
> restano aperti sono il KPI 2 dei casi a, b, d: il valore atteso include i ratei e risconti attivi nel
> numeratore, il codice li esclude per scelta documentata (`definitions.md`, «Decisioni») e coincide con
> l'alternativa «senza ratei e risconti attivi (D) al numeratore». Sono in un test `#[ignore]`.

Legenda aggregati: LI liquidita' immediate = C.IV; LD liquidita' differite = C.II.entro + C.III + D attivo
+ B.III.entro + A attivo; RIM = C.I; AC = LI + LD + RIM; AF = B.I + B.II + (B.III - B.III.entro) + C.II.oltre;
PC = D.entro + E; PCons = D.oltre + C (TFR) + B (fondi); PN = somma A.I..A.X; MT (mezzi di terzi) = B + C + D + E.

## Caso `a_ordinario_sano` — Meccanica Valdoro S.p.A. (nome di fantasia)

Bilancio ordinario art. 2424 c.c., impresa manifatturiera sana. Crediti oltre 12 mesi, debiti oltre 12 mesi, TFR, fondi, ratei e risconti tutti diversi da zero; crediti immobilizzati esigibili entro 12 mesi 30.000; riserva negativa azioni proprie -40.000. D.12 e D.13 interamente entro 12 mesi.

| Voce | Importo |
|---|---:|
| Att.A | 0 |
| Att.B.I | 120.000 |
| Att.B.II | 1.850.000 |
| Att.B.III | 230.000 |
| Att.C.I | 640.000 |
| Att.C.II.entro | 910.000 |
| Att.C.II.oltre | 60.000 |
| Att.C.III | 50.000 |
| Att.C.IV | 285.000 |
| Att.D | 25.000 |
| Att.B.III.entro | 30.000 |
| Pas.A.I | 500.000 |
| Pas.A.IV | 100.000 |
| Pas.A.VI | 780.000 |
| Pas.A.VIII | 150.000 |
| Pas.A.IX | 210.000 |
| Pas.A.X | -40.000 |
| Pas.B | 90.000 |
| Pas.C | 310.000 |
| Pas.D.entro | 1.280.000 |
| Pas.D.oltre | 750.000 |
| Pas.E | 40.000 |
| Pas.D.12 | 95.000 |
| Pas.D.13 | 62.000 |

Quadratura: totale attivo = **4.170.000**; patrimonio netto 1.700.000 + B + C + D + E 2.470.000 = **4.170.000** (bilancio in pareggio).

Aggregati: LI = 285.000; LD = 1.015.000; RIM = 640.000; AC = 1.940.000; AF = 2.230.000 (AC + AF = 4.170.000); PC = 1.320.000; PCons = 1.150.000; PN = 1.700.000 (PC + PCons + PN = 4.170.000); D = 2.030.000; MT = 2.470.000.

| # | KPI | Calcolo | Atteso | Nota |
|---:|---|---|---:|---|
| 1 | Indice di Liquidita' Corrente (Current Ratio) | AC / PC = 1.940.000 / 1.320.000 | **1.4697** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 2 | Indice di Liquidita' Immediata (Acid Test / Quick Ratio) | (AC - RIM) / PC = (1.940.000 - 640.000) / 1.320.000 = 1.300.000 / 1.320.000 | **0.9848** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 3 | Cash Ratio (etichetta app: Liquidita' "Ciclica") | C.IV / PC = 285.000 / 1.320.000 | **0.2159** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 4 | Indice di Indebitamento Netto (Debt to Equity) | MT / PN = 2.470.000 / 1.700.000 | **1.4529** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 5 | Indice di Indebitamento sul Totale Attivo (Debt Ratio) | MT / Totale attivo = 2.470.000 / 4.170.000 | **0.5923** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 6 | Capitale Circolante Netto | AC - PC = 1.940.000 - 1.320.000 | **620.000** | Importo in euro. |
| 7 | Indice di Rigidita' degli Attivi | AF / Totale attivo = 2.230.000 / 4.170.000 | **0.5348** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 8 | Indice di Elasticita' degli Attivi | AC / Totale attivo = 1.940.000 / 4.170.000 | **0.4652** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 9 | Indice di Copertura degli Immobilizzi | PN / AF = 1.700.000 / 2.230.000 | **0.7623** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 10 | Indice Debiti Tributari/Previdenziali su Attivo | (D.12 + D.13) / Totale attivo = (95.000 + 62.000) / 4.170.000 | **0.0376** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 11 | Patrimonio Netto Tangibile | PN - B.I = 1.700.000 - 120.000 | **1.580.000** | Importo in euro. |
| 12 | Moltiplicatore di Equita' (Equity Multiplier) | Totale attivo / PN = 4.170.000 / 1.700.000 | **2.4529** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 13 | Indebitamento a Lungo Termine su Equita' | D.oltre / PN = 750.000 / 1.700.000 | **0.4412** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 14 | Incidenza delle Attivita' Immateriali | B.I / Totale attivo = 120.000 / 4.170.000 | **0.0288** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 15 | Incidenza delle Attivita' Finanziarie | (B.III + C.III) / Totale attivo = (230.000 + 50.000) / 4.170.000 | **0.0671** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 16 | Copertura Attivita' Non Correnti | (PN + PCons) / AF = (1.700.000 + 1.150.000) / 2.230.000 = 2.850.000 / 2.230.000 | **1.2780** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 17 | Incidenza del Capitale Circolante Netto | (AC - PC) / Totale attivo = 620.000 / 4.170.000 | **0.1487** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 18 | Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Patrimonio Netto | (D + E) / PN = (2.030.000 + 40.000) / 1.700.000 | **1.2176** | Rapporto (numero puro), 4 decimali. |
| 19 | Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Totale Attivo | (D + E) / Totale attivo = (2.030.000 + 40.000) / 4.170.000 | **0.4964** | Rapporto (numero puro), 4 decimali. |

Valori con le definizioni alternative (non sono valori attesi; servono al riconciliatore per riconoscere quale definizione usa il codice):

- KPI 1: CNDCEC attivo a breve / passivo a breve (senza B.III entro) = 1.4470; C totale / D entro (senza riclassificazione) = 1.5195
- KPI 2: senza ratei e risconti attivi (D) al numeratore = 0.9659; solo (C.II entro + C.III + C.IV) / D entro = 0.9727
- KPI 3: (C.IV + C.III) / passivita' correnti = 0.2538; C.IV / D entro (senza E) = 0.2227
- KPI 4: D / PN (solo debiti) = 1.1941; (D + E) / PN = 1.2176; (D - C.IV) / PN (debiti netti di cassa) = 1.0265; aritmetica grezza mezzi di terzi / PN (anche con PN <= 0) = 1.4529
- KPI 5: D / totale attivo = 0.4868; (D + E) / totale attivo = 0.4964
- KPI 6: C totale - D entro (senza riclassificazione) = 665.000; (C entro + D) - (D entro + E), senza B.III entro = 590.000
- KPI 7: B / totale attivo (senza riclassificazione) = 0.5276
- KPI 8: (C + D) / totale attivo (senza riclassificazione) = 0.4724; attivo corrente / attivo fisso = 0.8700
- KPI 9: PN / B (immobilizzazioni da schema) = 0.7727; (PN + passivita' consolidate) / attivo fisso (quoziente secondario) = 1.2780
- KPI 11: PN - B.I - crediti verso soci (A attivo) = 1.580.000
- KPI 12: aritmetica grezza totale attivo / PN (anche con PN <= 0) = 2.4529
- KPI 13: (B + C + D oltre) / PN (passivita' consolidate) = 0.6765; (D oltre + C) / PN = 0.6235; aritmetica grezza D oltre / PN (anche con PN <= 0) = 0.4412
- KPI 14: B.I / B = 0.0545; B.I / PN = 0.0706
- KPI 15: solo B.III / totale attivo = 0.0552; (B.III + C.III + C.IV) / totale attivo = 0.1355
- KPI 16: (PN + D oltre) / attivo fisso (senza TFR e fondi) = 1.0987; (PN + B + C + D oltre) / B (immobilizzazioni da schema) = 1.2955; PN / attivo fisso (quoziente primario) = 0.7623
- KPI 17: (C totale - D entro) / totale attivo = 0.1595
- KPI 18 (letture alternative considerate, non valore atteso): lettura precedente dal solo nome, importo D - C.IV = 1.745.000; D lordo (senza sottrarre la cassa) = 2.030.000; D + E - C.IV = 1.785.000; D - C.IV - C.III = 1.695.000; B + D + E (passivita' totali meno TFR) = 2.160.000; B + D + E - C.IV = 1.875.000
- KPI 19 (letture alternative considerate, non valore atteso): lettura precedente dal solo nome, D / PN = 1.1941; (D + E) / PN (inverso indice CNDCEC adeguatezza patrimoniale) = 1.2176; (B + D + E) / PN = 1.2706; D / totale attivo = 0.4868; (D + E) / totale attivo = 0.4964; (B + D + E) / totale attivo = 0.5180; (D - C.IV) / PN = 1.0265; aritmetica grezza D / PN (anche con PN <= 0) = 1.1941

## Caso `b_crisi_pn_negativo` — Tessitura Brenzaglia S.r.l. (nome di fantasia)

Impresa in crisi: perdita d'esercizio -265.000, perdite a nuovo -140.000, patrimonio netto negativo -250.000, debiti tributari 230.000 (190.000 entro + 40.000 oltre 12 mesi, rateizzati) e previdenziali 120.000 (entro).

| Voce | Importo |
|---|---:|
| Att.A | 0 |
| Att.B.I | 45.000 |
| Att.B.II | 380.000 |
| Att.B.III | 15.000 |
| Att.C.I | 210.000 |
| Att.C.II.entro | 265.000 |
| Att.C.II.oltre | 20.000 |
| Att.C.IV | 12.000 |
| Att.D | 8.000 |
| Pas.A.I | 100.000 |
| Pas.A.IV | 20.000 |
| Pas.A.VI | 35.000 |
| Pas.A.VIII | -140.000 |
| Pas.A.IX | -265.000 |
| Pas.B | 30.000 |
| Pas.C | 145.000 |
| Pas.D.entro | 830.000 |
| Pas.D.oltre | 180.000 |
| Pas.E | 20.000 |
| Pas.D.12 | 230.000 |
| Pas.D.13 | 120.000 |

Quadratura: totale attivo = **955.000**; patrimonio netto -250.000 + B + C + D + E 1.205.000 = **955.000** (bilancio in pareggio).

Aggregati: LI = 12.000; LD = 273.000; RIM = 210.000; AC = 495.000; AF = 460.000 (AC + AF = 955.000); PC = 850.000; PCons = 355.000; PN = -250.000 (PC + PCons + PN = 955.000); D = 1.010.000; MT = 1.205.000.

| # | KPI | Calcolo | Atteso | Nota |
|---:|---|---|---:|---|
| 1 | Indice di Liquidita' Corrente (Current Ratio) | AC / PC = 495.000 / 850.000 | **0.5824** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 2 | Indice di Liquidita' Immediata (Acid Test / Quick Ratio) | (AC - RIM) / PC = (495.000 - 210.000) / 850.000 = 285.000 / 850.000 | **0.3353** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 3 | Cash Ratio (etichetta app: Liquidita' "Ciclica") | C.IV / PC = 12.000 / 850.000 | **0.0141** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 4 | Indice di Indebitamento Netto (Debt to Equity) | MT / PN = 1.205.000 / -250.000 | **n.d.** | Non significativo: patrimonio netto negativo. Il quoziente aritmetico (vedi alternatives, 'aritmetica grezza') e' negativo e fuorviante: mostrare 'n.s.' con avviso PN negativo. |
| 5 | Indice di Indebitamento sul Totale Attivo (Debt Ratio) | MT / Totale attivo = 1.205.000 / 955.000 | **1.2618** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 6 | Capitale Circolante Netto | AC - PC = 495.000 - 850.000 | **-355.000** | Importo in euro. |
| 7 | Indice di Rigidita' degli Attivi | AF / Totale attivo = 460.000 / 955.000 | **0.4817** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 8 | Indice di Elasticita' degli Attivi | AC / Totale attivo = 495.000 / 955.000 | **0.5183** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 9 | Indice di Copertura degli Immobilizzi | PN / AF = -250.000 / 460.000 | **-0.5435** | Rapporto (numero puro), arrotondato a 4 decimali. Patrimonio netto negativo: valore calcolabile ma da mostrare con avviso. |
| 10 | Indice Debiti Tributari/Previdenziali su Attivo | (D.12 + D.13) / Totale attivo = (230.000 + 120.000) / 955.000 | **0.3665** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 11 | Patrimonio Netto Tangibile | PN - B.I = -250.000 - 45.000 | **-295.000** | Importo in euro. Patrimonio netto negativo. |
| 12 | Moltiplicatore di Equita' (Equity Multiplier) | Totale attivo / PN = 955.000 / -250.000 | **n.d.** | Non significativo: patrimonio netto negativo. Il quoziente aritmetico (vedi alternatives, 'aritmetica grezza') e' negativo e fuorviante: mostrare 'n.s.' con avviso PN negativo. |
| 13 | Indebitamento a Lungo Termine su Equita' | D.oltre / PN = 180.000 / -250.000 | **n.d.** | Non significativo: patrimonio netto negativo. Il quoziente aritmetico (vedi alternatives, 'aritmetica grezza') e' negativo e fuorviante: mostrare 'n.s.' con avviso PN negativo. |
| 14 | Incidenza delle Attivita' Immateriali | B.I / Totale attivo = 45.000 / 955.000 | **0.0471** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 15 | Incidenza delle Attivita' Finanziarie | (B.III + C.III) / Totale attivo = (15.000 + 0) / 955.000 | **0.0157** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 16 | Copertura Attivita' Non Correnti | (PN + PCons) / AF = (-250.000 + 355.000) / 460.000 = 105.000 / 460.000 | **0.2283** | Rapporto (numero puro), arrotondato a 4 decimali. Patrimonio netto negativo: valore calcolabile ma da mostrare con avviso. |
| 17 | Incidenza del Capitale Circolante Netto | (AC - PC) / Totale attivo = -355.000 / 955.000 | **-0.3717** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 18 | Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Patrimonio Netto | (D + E) / PN = (1.010.000 + 20.000) / -250.000 | **n.s.** | Non significativo: patrimonio netto negativo o nullo. Mostrare 'n.s.'. |
| 19 | Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Totale Attivo | (D + E) / Totale attivo = (1.010.000 + 20.000) / 955.000 | **1.0785** | Rapporto (numero puro), 4 decimali. |

Valori con le definizioni alternative (non sono valori attesi; servono al riconciliatore per riconoscere quale definizione usa il codice):

- KPI 1: CNDCEC attivo a breve / passivo a breve (senza B.III entro) = 0.5824; C totale / D entro (senza riclassificazione) = 0.6108
- KPI 2: senza ratei e risconti attivi (D) al numeratore = 0.3259; solo (C.II entro + C.III + C.IV) / D entro = 0.3337
- KPI 3: (C.IV + C.III) / passivita' correnti = 0.0141; C.IV / D entro (senza E) = 0.0145
- KPI 4: D / PN (solo debiti) = -4.0400; (D + E) / PN = -4.1200; (D - C.IV) / PN (debiti netti di cassa) = -3.9920; aritmetica grezza mezzi di terzi / PN (anche con PN <= 0) = -4.8200
- KPI 5: D / totale attivo = 1.0576; (D + E) / totale attivo = 1.0785
- KPI 6: C totale - D entro (senza riclassificazione) = -323.000; (C entro + D) - (D entro + E), senza B.III entro = -355.000
- KPI 7: B / totale attivo (senza riclassificazione) = 0.4607
- KPI 8: (C + D) / totale attivo (senza riclassificazione) = 0.5393; attivo corrente / attivo fisso = 1.0761
- KPI 9: PN / B (immobilizzazioni da schema) = -0.5682; (PN + passivita' consolidate) / attivo fisso (quoziente secondario) = 0.2283
- KPI 11: PN - B.I - crediti verso soci (A attivo) = -295.000
- KPI 12: aritmetica grezza totale attivo / PN (anche con PN <= 0) = -3.8200
- KPI 13: (B + C + D oltre) / PN (passivita' consolidate) = -1.4200; (D oltre + C) / PN = -1.3000; aritmetica grezza D oltre / PN (anche con PN <= 0) = -0.7200
- KPI 14: B.I / B = 0.1023; B.I / PN = -0.1800
- KPI 15: solo B.III / totale attivo = 0.0157; (B.III + C.III + C.IV) / totale attivo = 0.0283
- KPI 16: (PN + D oltre) / attivo fisso (senza TFR e fondi) = -0.1522; (PN + B + C + D oltre) / B (immobilizzazioni da schema) = 0.2386; PN / attivo fisso (quoziente primario) = -0.5435
- KPI 17: (C totale - D entro) / totale attivo = -0.3382
- KPI 18 (letture alternative considerate, non valore atteso): lettura precedente dal solo nome, importo D - C.IV = 998.000; D lordo (senza sottrarre la cassa) = 1.010.000; D + E - C.IV = 1.018.000; D - C.IV - C.III = 998.000; B + D + E (passivita' totali meno TFR) = 1.060.000; B + D + E - C.IV = 1.048.000
- KPI 19 (letture alternative considerate, non valore atteso): lettura precedente dal solo nome, D / PN = n.d.; (D + E) / PN (inverso indice CNDCEC adeguatezza patrimoniale) = -4.1200; (B + D + E) / PN = -4.2400; D / totale attivo = 1.0576; (D + E) / totale attivo = 1.0785; (B + D + E) / totale attivo = 1.1099; (D - C.IV) / PN = -3.9920; aritmetica grezza D / PN (anche con PN <= 0) = -4.0400

## Caso `c_denominatori_zero` — Servizi Lunaperta S.r.l. (nome di fantasia)

Caso limite: nessuna passivita' corrente (D entro = 0, E = 0) e nessun attivo fisso (B = 0, C.II oltre = 0). Solo crediti a breve, cassa, patrimonio netto e un debito oltre 12 mesi.

| Voce | Importo |
|---|---:|
| Att.A | 0 |
| Att.C.II.entro | 10.000 |
| Att.C.IV | 50.000 |
| Pas.A.I | 10.000 |
| Pas.A.VI | 25.000 |
| Pas.A.IX | 5.000 |
| Pas.D.oltre | 20.000 |

Quadratura: totale attivo = **60.000**; patrimonio netto 40.000 + B + C + D + E 20.000 = **60.000** (bilancio in pareggio).

Aggregati: LI = 50.000; LD = 10.000; RIM = 0; AC = 60.000; AF = 0 (AC + AF = 60.000); PC = 0; PCons = 20.000; PN = 40.000 (PC + PCons + PN = 60.000); D = 20.000; MT = 20.000.

| # | KPI | Calcolo | Atteso | Nota |
|---:|---|---|---:|---|
| 1 | Indice di Liquidita' Corrente (Current Ratio) | AC / PC = 60.000 / 0 | **n.d.** | Indefinito: passivita' correnti (D.entro + E) = 0. Mostrare 'n.d.', non zero ne' infinito. |
| 2 | Indice di Liquidita' Immediata (Acid Test / Quick Ratio) | (AC - RIM) / PC = (60.000 - 0) / 0 = 60.000 / 0 | **n.d.** | Indefinito: passivita' correnti (D.entro + E) = 0. Mostrare 'n.d.', non zero ne' infinito. |
| 3 | Cash Ratio (etichetta app: Liquidita' "Ciclica") | C.IV / PC = 50.000 / 0 | **n.d.** | Indefinito: passivita' correnti (D.entro + E) = 0. Mostrare 'n.d.', non zero ne' infinito. |
| 4 | Indice di Indebitamento Netto (Debt to Equity) | MT / PN = 20.000 / 40.000 | **0.5000** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 5 | Indice di Indebitamento sul Totale Attivo (Debt Ratio) | MT / Totale attivo = 20.000 / 60.000 | **0.3333** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 6 | Capitale Circolante Netto | AC - PC = 60.000 - 0 | **60.000** | Importo in euro. |
| 7 | Indice di Rigidita' degli Attivi | AF / Totale attivo = 0 / 60.000 | **0** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 8 | Indice di Elasticita' degli Attivi | AC / Totale attivo = 60.000 / 60.000 | **1** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 9 | Indice di Copertura degli Immobilizzi | PN / AF = 40.000 / 0 | **n.d.** | Indefinito: attivo fisso = 0. Mostrare 'n.d.'. |
| 10 | Indice Debiti Tributari/Previdenziali su Attivo | (D.12 + D.13) / Totale attivo = (0 + 0) / 60.000 | **0** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 11 | Patrimonio Netto Tangibile | PN - B.I = 40.000 - 0 | **40.000** | Importo in euro. |
| 12 | Moltiplicatore di Equita' (Equity Multiplier) | Totale attivo / PN = 60.000 / 40.000 | **1.5000** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 13 | Indebitamento a Lungo Termine su Equita' | D.oltre / PN = 20.000 / 40.000 | **0.5000** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 14 | Incidenza delle Attivita' Immateriali | B.I / Totale attivo = 0 / 60.000 | **0** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 15 | Incidenza delle Attivita' Finanziarie | (B.III + C.III) / Totale attivo = (0 + 0) / 60.000 | **0** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 16 | Copertura Attivita' Non Correnti | (PN + PCons) / AF = (40.000 + 20.000) / 0 = 60.000 / 0 | **n.d.** | Indefinito: attivo fisso = 0. Mostrare 'n.d.'. |
| 17 | Incidenza del Capitale Circolante Netto | (AC - PC) / Totale attivo = 60.000 / 60.000 | **1** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 18 | Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Patrimonio Netto | (D + E) / PN = (20.000 + 0) / 40.000 | **0.5000** | Rapporto (numero puro), 4 decimali. |
| 19 | Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Totale Attivo | (D + E) / Totale attivo = (20.000 + 0) / 60.000 | **0.3333** | Rapporto (numero puro), 4 decimali. |

Valori con le definizioni alternative (non sono valori attesi; servono al riconciliatore per riconoscere quale definizione usa il codice):

- KPI 1: CNDCEC attivo a breve / passivo a breve (senza B.III entro) = n.d.; C totale / D entro (senza riclassificazione) = n.d.
- KPI 2: senza ratei e risconti attivi (D) al numeratore = n.d.; solo (C.II entro + C.III + C.IV) / D entro = n.d.
- KPI 3: (C.IV + C.III) / passivita' correnti = n.d.; C.IV / D entro (senza E) = n.d.
- KPI 4: D / PN (solo debiti) = 0.5000; (D + E) / PN = 0.5000; (D - C.IV) / PN (debiti netti di cassa) = -0.7500; aritmetica grezza mezzi di terzi / PN (anche con PN <= 0) = 0.5000
- KPI 5: D / totale attivo = 0.3333; (D + E) / totale attivo = 0.3333
- KPI 6: C totale - D entro (senza riclassificazione) = 60.000; (C entro + D) - (D entro + E), senza B.III entro = 60.000
- KPI 7: B / totale attivo (senza riclassificazione) = 0
- KPI 8: (C + D) / totale attivo (senza riclassificazione) = 1; attivo corrente / attivo fisso = n.d.
- KPI 9: PN / B (immobilizzazioni da schema) = n.d.; (PN + passivita' consolidate) / attivo fisso (quoziente secondario) = n.d.
- KPI 11: PN - B.I - crediti verso soci (A attivo) = 40.000
- KPI 12: aritmetica grezza totale attivo / PN (anche con PN <= 0) = 1.5000
- KPI 13: (B + C + D oltre) / PN (passivita' consolidate) = 0.5000; (D oltre + C) / PN = 0.5000; aritmetica grezza D oltre / PN (anche con PN <= 0) = 0.5000
- KPI 14: B.I / B = n.d.; B.I / PN = 0
- KPI 15: solo B.III / totale attivo = 0; (B.III + C.III + C.IV) / totale attivo = 0.8333
- KPI 16: (PN + D oltre) / attivo fisso (senza TFR e fondi) = n.d.; (PN + B + C + D oltre) / B (immobilizzazioni da schema) = n.d.; PN / attivo fisso (quoziente primario) = n.d.
- KPI 17: (C totale - D entro) / totale attivo = 1
- KPI 18 (letture alternative considerate, non valore atteso): lettura precedente dal solo nome, importo D - C.IV = -30.000; D lordo (senza sottrarre la cassa) = 20.000; D + E - C.IV = -30.000; D - C.IV - C.III = -30.000; B + D + E (passivita' totali meno TFR) = 20.000; B + D + E - C.IV = -30.000
- KPI 19 (letture alternative considerate, non valore atteso): lettura precedente dal solo nome, D / PN = 0.5000; (D + E) / PN (inverso indice CNDCEC adeguatezza patrimoniale) = 0.5000; (B + D + E) / PN = 0.5000; D / totale attivo = 0.3333; (D + E) / totale attivo = 0.3333; (B + D + E) / totale attivo = 0.3333; (D - C.IV) / PN = -0.7500; aritmetica grezza D / PN (anche con PN <= 0) = 0.5000

## Caso `d_abbreviato` — Officina Pietrachiara S.r.l. (nome di fantasia)

Bilancio abbreviato art. 2435-bis c.c.: solo voci con lettere maiuscole e numeri romani, con separata indicazione di crediti C.II e debiti D oltre 12 mesi. Non disponibili: D.12, D.13 e la quota entro 12 mesi dei crediti in B.III (input null).

| Voce | Importo |
|---|---:|
| Att.A | 0 |
| Att.B.I | 18.000 |
| Att.B.II | 240.000 |
| Att.B.III | 12.000 |
| Att.C.I | 95.000 |
| Att.C.II.entro | 180.000 |
| Att.C.II.oltre | 15.000 |
| Att.C.IV | 44.000 |
| Att.D | 6.000 |
| Att.B.III.entro | non disponibile |
| Pas.A.I | 50.000 |
| Pas.A.IV | 10.000 |
| Pas.A.VI | 96.000 |
| Pas.A.IX | 24.000 |
| Pas.B | 12.000 |
| Pas.C | 68.000 |
| Pas.D.entro | 265.000 |
| Pas.D.oltre | 75.000 |
| Pas.E | 10.000 |
| Pas.D.12 | non disponibile |
| Pas.D.13 | non disponibile |

Quadratura: totale attivo = **610.000**; patrimonio netto 180.000 + B + C + D + E 430.000 = **610.000** (bilancio in pareggio).

Aggregati: LI = 44.000; LD = 186.000; RIM = 95.000; AC = 325.000; AF = 285.000 (AC + AF = 610.000); PC = 275.000; PCons = 155.000; PN = 180.000 (PC + PCons + PN = 610.000); D = 340.000; MT = 430.000.

| # | KPI | Calcolo | Atteso | Nota |
|---:|---|---|---:|---|
| 1 | Indice di Liquidita' Corrente (Current Ratio) | AC / PC = 325.000 / 275.000 | **1.1818** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 2 | Indice di Liquidita' Immediata (Acid Test / Quick Ratio) | (AC - RIM) / PC = (325.000 - 95.000) / 275.000 = 230.000 / 275.000 | **0.8364** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 3 | Cash Ratio (etichetta app: Liquidita' "Ciclica") | C.IV / PC = 44.000 / 275.000 | **0.1600** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 4 | Indice di Indebitamento Netto (Debt to Equity) | MT / PN = 430.000 / 180.000 | **2.3889** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 5 | Indice di Indebitamento sul Totale Attivo (Debt Ratio) | MT / Totale attivo = 430.000 / 610.000 | **0.7049** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 6 | Capitale Circolante Netto | AC - PC = 325.000 - 275.000 | **50.000** | Importo in euro. |
| 7 | Indice di Rigidita' degli Attivi | AF / Totale attivo = 285.000 / 610.000 | **0.4672** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 8 | Indice di Elasticita' degli Attivi | AC / Totale attivo = 325.000 / 610.000 | **0.5328** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 9 | Indice di Copertura degli Immobilizzi | PN / AF = 180.000 / 285.000 | **0.6316** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 10 | Indice Debiti Tributari/Previdenziali su Attivo | D.12 e D.13 non disponibili | **n.d.** | Non calcolabile: D.12 e D.13 non sono voci dello schema abbreviato (art. 2435-bis); mostrare 'n.d.', non zero. |
| 11 | Patrimonio Netto Tangibile | PN - B.I = 180.000 - 18.000 | **162.000** | Importo in euro. |
| 12 | Moltiplicatore di Equita' (Equity Multiplier) | Totale attivo / PN = 610.000 / 180.000 | **3.3889** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 13 | Indebitamento a Lungo Termine su Equita' | D.oltre / PN = 75.000 / 180.000 | **0.4167** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 14 | Incidenza delle Attivita' Immateriali | B.I / Totale attivo = 18.000 / 610.000 | **0.0295** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 15 | Incidenza delle Attivita' Finanziarie | (B.III + C.III) / Totale attivo = (12.000 + 0) / 610.000 | **0.0197** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 16 | Copertura Attivita' Non Correnti | (PN + PCons) / AF = (180.000 + 155.000) / 285.000 = 335.000 / 285.000 | **1.1754** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 17 | Incidenza del Capitale Circolante Netto | (AC - PC) / Totale attivo = 50.000 / 610.000 | **0.0820** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 18 | Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Patrimonio Netto | (D + E) / PN = (340.000 + 10.000) / 180.000 | **1.9444** | Rapporto (numero puro), 4 decimali. |
| 19 | Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Totale Attivo | (D + E) / Totale attivo = (340.000 + 10.000) / 610.000 | **0.5738** | Rapporto (numero puro), 4 decimali. |

Valori con le definizioni alternative (non sono valori attesi; servono al riconciliatore per riconoscere quale definizione usa il codice):

- KPI 1: CNDCEC attivo a breve / passivo a breve (senza B.III entro) = 1.1818; C totale / D entro (senza riclassificazione) = 1.2604
- KPI 2: senza ratei e risconti attivi (D) al numeratore = 0.8145; solo (C.II entro + C.III + C.IV) / D entro = 0.8453
- KPI 3: (C.IV + C.III) / passivita' correnti = 0.1600; C.IV / D entro (senza E) = 0.1660
- KPI 4: D / PN (solo debiti) = 1.8889; (D + E) / PN = 1.9444; (D - C.IV) / PN (debiti netti di cassa) = 1.6444; aritmetica grezza mezzi di terzi / PN (anche con PN <= 0) = 2.3889
- KPI 5: D / totale attivo = 0.5574; (D + E) / totale attivo = 0.5738
- KPI 6: C totale - D entro (senza riclassificazione) = 69.000; (C entro + D) - (D entro + E), senza B.III entro = 50.000
- KPI 7: B / totale attivo (senza riclassificazione) = 0.4426
- KPI 8: (C + D) / totale attivo (senza riclassificazione) = 0.5574; attivo corrente / attivo fisso = 1.1404
- KPI 9: PN / B (immobilizzazioni da schema) = 0.6667; (PN + passivita' consolidate) / attivo fisso (quoziente secondario) = 1.1754
- KPI 11: PN - B.I - crediti verso soci (A attivo) = 162.000
- KPI 12: aritmetica grezza totale attivo / PN (anche con PN <= 0) = 3.3889
- KPI 13: (B + C + D oltre) / PN (passivita' consolidate) = 0.8611; (D oltre + C) / PN = 0.7944; aritmetica grezza D oltre / PN (anche con PN <= 0) = 0.4167
- KPI 14: B.I / B = 0.0667; B.I / PN = 0.1000
- KPI 15: solo B.III / totale attivo = 0.0197; (B.III + C.III + C.IV) / totale attivo = 0.0918
- KPI 16: (PN + D oltre) / attivo fisso (senza TFR e fondi) = 0.8947; (PN + B + C + D oltre) / B (immobilizzazioni da schema) = 1.2407; PN / attivo fisso (quoziente primario) = 0.6316
- KPI 17: (C totale - D entro) / totale attivo = 0.1131
- KPI 18 (letture alternative considerate, non valore atteso): lettura precedente dal solo nome, importo D - C.IV = 296.000; D lordo (senza sottrarre la cassa) = 340.000; D + E - C.IV = 306.000; D - C.IV - C.III = 296.000; B + D + E (passivita' totali meno TFR) = 362.000; B + D + E - C.IV = 318.000
- KPI 19 (letture alternative considerate, non valore atteso): lettura precedente dal solo nome, D / PN = 1.8889; (D + E) / PN (inverso indice CNDCEC adeguatezza patrimoniale) = 1.9444; (B + D + E) / PN = 2.0111; D / totale attivo = 0.5574; (D + E) / totale attivo = 0.5738; (B + D + E) / totale attivo = 0.5934; (D - C.IV) / PN = 1.6444; aritmetica grezza D / PN (anche con PN <= 0) = 1.8889

## Caso `e_pn_zero_attivo_corrente_zero` — Immobiliare Fontescura S.r.l. (nome di fantasia)

Caso limite aggiuntivo: patrimonio netto esattamente zero (capitale 10.000, perdita -10.000) e attivo corrente zero (solo immobilizzazioni materiali), debiti tutti a breve.

| Voce | Importo |
|---|---:|
| Att.A | 0 |
| Att.B.II | 100.000 |
| Pas.A.I | 10.000 |
| Pas.A.IX | -10.000 |
| Pas.D.entro | 100.000 |

Quadratura: totale attivo = **100.000**; patrimonio netto 0 + B + C + D + E 100.000 = **100.000** (bilancio in pareggio).

Aggregati: LI = 0; LD = 0; RIM = 0; AC = 0; AF = 100.000 (AC + AF = 100.000); PC = 100.000; PCons = 0; PN = 0 (PC + PCons + PN = 100.000); D = 100.000; MT = 100.000.

| # | KPI | Calcolo | Atteso | Nota |
|---:|---|---|---:|---|
| 1 | Indice di Liquidita' Corrente (Current Ratio) | AC / PC = 0 / 100.000 | **0** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 2 | Indice di Liquidita' Immediata (Acid Test / Quick Ratio) | (AC - RIM) / PC = (0 - 0) / 100.000 = 0 / 100.000 | **0** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 3 | Cash Ratio (etichetta app: Liquidita' "Ciclica") | C.IV / PC = 0 / 100.000 | **0** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 4 | Indice di Indebitamento Netto (Debt to Equity) | MT / PN = 100.000 / 0 | **n.d.** | Indefinito: patrimonio netto = 0 (denominatore nullo). Mostrare 'n.d.'. |
| 5 | Indice di Indebitamento sul Totale Attivo (Debt Ratio) | MT / Totale attivo = 100.000 / 100.000 | **1** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 6 | Capitale Circolante Netto | AC - PC = 0 - 100.000 | **-100.000** | Importo in euro. |
| 7 | Indice di Rigidita' degli Attivi | AF / Totale attivo = 100.000 / 100.000 | **1** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 8 | Indice di Elasticita' degli Attivi | AC / Totale attivo = 0 / 100.000 | **0** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 9 | Indice di Copertura degli Immobilizzi | PN / AF = 0 / 100.000 | **0** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 10 | Indice Debiti Tributari/Previdenziali su Attivo | (D.12 + D.13) / Totale attivo = (0 + 0) / 100.000 | **0** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 11 | Patrimonio Netto Tangibile | PN - B.I = 0 - 0 | **0** | Importo in euro. |
| 12 | Moltiplicatore di Equita' (Equity Multiplier) | Totale attivo / PN = 100.000 / 0 | **n.d.** | Indefinito: patrimonio netto = 0 (denominatore nullo). Mostrare 'n.d.'. |
| 13 | Indebitamento a Lungo Termine su Equita' | D.oltre / PN = 0 / 0 | **n.d.** | Indefinito: patrimonio netto = 0 (denominatore nullo). Mostrare 'n.d.'. |
| 14 | Incidenza delle Attivita' Immateriali | B.I / Totale attivo = 0 / 100.000 | **0** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 15 | Incidenza delle Attivita' Finanziarie | (B.III + C.III) / Totale attivo = (0 + 0) / 100.000 | **0** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 16 | Copertura Attivita' Non Correnti | (PN + PCons) / AF = (0 + 0) / 100.000 = 0 / 100.000 | **0** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 17 | Incidenza del Capitale Circolante Netto | (AC - PC) / Totale attivo = -100.000 / 100.000 | **-1** | Rapporto (numero puro), arrotondato a 4 decimali. |
| 18 | Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Patrimonio Netto | (D + E) / PN = (100.000 + 0) / 0 | **n.s.** | Non significativo: patrimonio netto negativo o nullo. Mostrare 'n.s.'. |
| 19 | Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Totale Attivo | (D + E) / Totale attivo = (100.000 + 0) / 100.000 | **1.0000** | Rapporto (numero puro), 4 decimali. |

Valori con le definizioni alternative (non sono valori attesi; servono al riconciliatore per riconoscere quale definizione usa il codice):

- KPI 1: CNDCEC attivo a breve / passivo a breve (senza B.III entro) = 0; C totale / D entro (senza riclassificazione) = 0
- KPI 2: senza ratei e risconti attivi (D) al numeratore = 0; solo (C.II entro + C.III + C.IV) / D entro = 0
- KPI 3: (C.IV + C.III) / passivita' correnti = 0; C.IV / D entro (senza E) = 0
- KPI 4: D / PN (solo debiti) = n.d.; (D + E) / PN = n.d.; (D - C.IV) / PN (debiti netti di cassa) = n.d.; aritmetica grezza mezzi di terzi / PN (anche con PN <= 0) = n.d.
- KPI 5: D / totale attivo = 1; (D + E) / totale attivo = 1
- KPI 6: C totale - D entro (senza riclassificazione) = -100.000; (C entro + D) - (D entro + E), senza B.III entro = -100.000
- KPI 7: B / totale attivo (senza riclassificazione) = 1
- KPI 8: (C + D) / totale attivo (senza riclassificazione) = 0; attivo corrente / attivo fisso = 0
- KPI 9: PN / B (immobilizzazioni da schema) = 0; (PN + passivita' consolidate) / attivo fisso (quoziente secondario) = 0
- KPI 11: PN - B.I - crediti verso soci (A attivo) = 0
- KPI 12: aritmetica grezza totale attivo / PN (anche con PN <= 0) = n.d.
- KPI 13: (B + C + D oltre) / PN (passivita' consolidate) = n.d.; (D oltre + C) / PN = n.d.; aritmetica grezza D oltre / PN (anche con PN <= 0) = n.d.
- KPI 14: B.I / B = 0; B.I / PN = n.d.
- KPI 15: solo B.III / totale attivo = 0; (B.III + C.III + C.IV) / totale attivo = 0
- KPI 16: (PN + D oltre) / attivo fisso (senza TFR e fondi) = 0; (PN + B + C + D oltre) / B (immobilizzazioni da schema) = 0; PN / attivo fisso (quoziente primario) = 0
- KPI 17: (C totale - D entro) / totale attivo = -1
- KPI 18 (letture alternative considerate, non valore atteso): lettura precedente dal solo nome, importo D - C.IV = 100.000; D lordo (senza sottrarre la cassa) = 100.000; D + E - C.IV = 100.000; D - C.IV - C.III = 100.000; B + D + E (passivita' totali meno TFR) = 100.000; B + D + E - C.IV = 100.000
- KPI 19 (letture alternative considerate, non valore atteso): lettura precedente dal solo nome, D / PN = n.d.; (D + E) / PN (inverso indice CNDCEC adeguatezza patrimoniale) = n.d.; (B + D + E) / PN = n.d.; D / totale attivo = 1; (D + E) / totale attivo = 1; (B + D + E) / totale attivo = 1; (D - C.IV) / PN = n.d.; aritmetica grezza D / PN (anche con PN <= 0) = n.d.

