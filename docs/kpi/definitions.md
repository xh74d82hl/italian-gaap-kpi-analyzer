# Definizioni dei 19 KPI — derivazione indipendente

Derivate da legge, principi contabili e letteratura **senza leggere il codice dell'applicazione**.
Data di consultazione delle fonti: 2026-12-24. Casi numerici: `docs/kpi/golden-cases.md`,
`tests/golden/cases.json`.

Convenzione: `da verificare` = affermazione scritta a memoria, la fonte non e' stata aperta in questa
sessione. Va controllata prima di usarla come regola.

## Fonti

| Id | Fonte | Stato |
|---|---|---|
| S1 | D.Lgs. 17 giugno 2022, n. 83, GU Serie Generale n. 152 del 1-7-2022, <https://www.gazzettaufficiale.it/eli/id/2022/07/01/22G00090/sg> | **Aperta**: sulla pagina GU letti titolo, estremi ed «Entrata in vigore del provvedimento: 15/07/2022». Articolato letto su una copia della stampa «atto completo» di gazzettaufficiale.it, <https://www.cittametropolitana.bo.it/imprese/Engine/RAServeFile.php/f/allegati/D.lgs._17.06.22_n._83.pdf>: art. 2 (nuovo art. 3, co. 4, CCII), art. 6 (sostituzione del Titolo II, art. 25-novies). |
| S2 | CNDCEC, «Crisi d'impresa – Gli indici dell'allerta», 20 ottobre 2019 (ex art. 13, co. 2, CCII), copia su <http://www.fisco7.it/wp-content/uploads/cndcec_DOC_ott_2019.pdf> (50 pagine; riporta al suo interno «bozza del 19 ottobre 2019») | **Aperta**: letti § 3.1 (gerarchia degli indici) e § 3.2 (modalita' di calcolo). La tabella delle soglie settoriali (pag. 18, immagine) e' stata letta visivamente dalla pagina renderizzata: tutti i valori riportati al KPI 10 sono confermati. |
| S3 | Codice civile, R.D. 16 marzo 1942, n. 262, Normattiva (testo vigente, atto aggiornato al 15/12/2026), <https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:regio.decreto:1942-03-16;262:2~art2424> (stesso schema di URL con `~art2424bis`, `~art2435bis`, `~art2435ter`) | **Aperta e letta**: art. 2424 (schema completo), art. 2424-bis co. 1–3, art. 2435-bis, art. 2435-ter. **Non letti**: artt. 2423-ter, 2425, 2357-ter, 2447, 2482-ter (`da verificare`). |
| S4 | OIC 15 «Crediti» (testo dicembre 2016, aggiornato con gli emendamenti fino al 18 marzo 2024), par. 21, <https://fondazioneoic.eu/wp-content/uploads/2024/11/2024-03-OIC-15-Crediti.pdf>; altri OIC (12, 19, 20, 21, 24, 25, 28, 31) su <https://www.fondazioneoic.eu> | **OIC 15 par. 21 aperto e letto.** Gli altri OIC **non aperti**: ogni richiamo e' `da verificare`. |
| S5 | CNDCEC, documenti sulla relazione sulla gestione ex art. 2428 c.c. (indicatori finanziari, posizione finanziaria netta) | **Non aperta**: `da verificare`. |
| S6 | Manualistica di analisi di bilancio (riclassificazione finanziaria, quozienti di struttura e di liquidita') | **Non aperta**: nessun titolo citato perche' non verificabile in sessione; le soglie di prassi sono tutte `da verificare`. |
| S7 | D.Lgs. 12 gennaio 2019, n. 14 (CCII), artt. 3, 13 (testo originario), 25-novies; D.Lgs. 139/2015; D.Lgs. 125/2024 | Artt. 3, co. 4, e 25-novies CCII **letti nel testo introdotto dal D.Lgs. 83/2022** (S1). Modifiche successive a quel testo, D.Lgs. 139/2015 e D.Lgs. 125/2024: non aperti, `da verificare`. |
| S8 | Fonti secondarie viste solo come estratti di ricerca web (non aperte): tesi LUISS e guida scudopmi.com sulle soglie CNDCEC | Solo riscontro: coerenti con S2. Non usate come fonte. |

## Schema art. 2424 c.c. e codici usati

Schema verificato sul testo vigente dell'art. 2424 c.c. (S3, letto). Codici usati in `cases.json`. Le voci A.VII e A.X, D attivo ed E passivo nella forma attuale derivano dal D.Lgs. 139/2015, applicabile ai bilanci degli esercizi iniziati dal 1° gennaio 2016 (nota di aggiornamento 246 all'art. 2424, letta).

| Codice | Voce | Nota |
|---|---|---|
| `Att.A` | A) Crediti verso soci per versamenti ancora dovuti | con separata indicazione della parte gia' richiamata |
| `Att.B.I` | B.I Immobilizzazioni immateriali | |
| `Att.B.II` | B.II Immobilizzazioni materiali | |
| `Att.B.III` | B.III Immobilizzazioni finanziarie (totale) | per i crediti, separata indicazione degli importi esigibili **entro** l'esercizio successivo |
| `Att.B.III.entro` | di cui crediti in B.III esigibili entro 12 mesi | «di cui», gia' compreso in `Att.B.III` |
| `Att.C.I` | C.I Rimanenze | |
| `Att.C.II.entro` / `Att.C.II.oltre` | C.II Crediti, esigibili entro / **oltre** l'esercizio successivo | |
| `Att.C.III` | C.III Attivita' finanziarie che non costituiscono immobilizzazioni | |
| `Att.C.IV` | C.IV Disponibilita' liquide | |
| `Att.D` | D) Ratei e risconti attivi | |
| `Pas.A.I` … `Pas.A.X` | A) Patrimonio netto: I capitale, II sovrapprezzo, III rivalutazione, IV legale, V statutarie, VI altre riserve, VII riserva per operazioni di copertura dei flussi finanziari attesi, VIII utili (perdite) a nuovo, IX utile (perdita) dell'esercizio, X riserva negativa per azioni proprie in portafoglio | A.X ha segno negativo |
| `Pas.B` | B) Fondi per rischi e oneri | |
| `Pas.C` | C) Trattamento di fine rapporto di lavoro subordinato | |
| `Pas.D.entro` / `Pas.D.oltre` | D) Debiti, esigibili entro / **oltre** l'esercizio successivo | |
| `Pas.D.12`, `Pas.D.13` | D.12 debiti tributari; D.13 debiti verso istituti di previdenza e di sicurezza sociale | «di cui» (entro + oltre), gia' compresi in D |
| `Pas.E` | E) Ratei e risconti passivi | |

Totale attivo `TA = A + B.I + B.II + B.III + C.I + C.II + C.III + C.IV + D`.
Patrimonio netto `PN = A.I + … + A.X`. Totale passivo `= PN + B + C + D + E = TA`.

### Riclassificazione finanziaria (criterio di liquidita'/esigibilita')

| Aggregato | Voci | Motivo |
|---|---|---|
| Liquidita' immediate `LI` | `C.IV` | solo denaro e depositi; `C.III` non e' garantito liquidabile a vista |
| Liquidita' differite `LD` | `C.II.entro + C.III + D_att + B.III.entro + A_att (parte richiamata)` | il «di cui entro» di B.III esiste proprio per questo: OIC 15 par. 21 (letto): la classificazione fra attivo circolante e immobilizzazioni finanziarie «prescinde dal principio dell'esigibilita'» e segue la destinazione; per questo la legge chiede il «di cui entro» in B.III.2 e il «di cui oltre» in C.II |
| Rimanenze `RIM` | `C.I` | |
| Attivo corrente `AC` | `LI + LD + RIM` | |
| Attivo fisso `AF` | `B.I + B.II + (B.III − B.III.entro) + C.II.oltre` (+ parte non richiamata di A) | i crediti oltre 12 mesi di C.II non sono attivo corrente |
| Passivita' correnti `PC` | `D.entro + E` (senza `E.oltre`, se compilato) | coincide con il «passivo a breve termine» CNDCEC (S2 § 3.2) |
| Passivita' consolidate `PCons` | `D.oltre + C + B` (piu' `E.oltre`, se compilato) | TFR e fondi senza scadenza a breve nota dallo schema |
| Mezzi propri | `PN` | A.X e' gia' in deduzione; la perdita e' gia' compresa |
| Mezzi di terzi `MT` | `B + C + D + E` | `= TA − PN` |

Identita': `AC + AF = TA`; `PC + PCons + PN = TA`.

Trattamenti comuni a tutti i KPI (richiamati sotto come «trattamenti comuni»):

- **Crediti oltre 12 mesi in C.II**: attivo fisso, mai nei numeratori di liquidita' ne' nel CCN.
- **Crediti entro 12 mesi in B.III**: attivo corrente (liquidita' differite). Variante CNDCEC (S2): non li
  conta, perche' definisce l'attivo a breve come voce C entro + voce D.
- **Debiti oltre 12 mesi**: passivita' consolidate; mai nel denominatore degli indici di liquidita'.
- **Ratei e risconti attivi**: lo schema non ne da' la scadenza ne' la ripartizione ratei/risconti; per
  default tutti a breve (come S2). I risconti non sono moneta: per il quick ratio e' una scelta discutibile
  (vedi KPI 2).
- **Ratei e risconti passivi**: per default passivita' correnti (come S2). I risconti pluriennali
  (es. contributi in conto impianti) gonfiano le passivita' correnti: limite da dichiarare.
- **TFR**: passivita' consolidata. Non e' nella classe D «Debiti».
- **Fondi rischi**: passivita' consolidata, non «debito» in senso stretto.
- **Crediti verso soci (A attivo)**: parte richiamata in liquidita' differite; parte non richiamata in
  attivo fisso oppure, prudenzialmente, in deduzione dal patrimonio netto (S2 la deduce dal PN per l'indice
  di adeguatezza patrimoniale). Con un solo importo `Att.A` senza «di cui»: scelta qui adottata = tutto in
  `LD`. **Nei casi golden `Att.A` e' sempre 0**, quindi i valori attesi non dipendono da questa scelta.
- **Azioni proprie**: lo schema vigente non ha piu' una voce dell'attivo per le azioni proprie; il PN contiene
  la voce A.X «Riserva negativa per azioni proprie in portafoglio» (S3, letto; esercizi dal 1° gennaio 2016). Nessuna rettifica ulteriore: sottrarle di nuovo sarebbe un doppio conteggio.
- **Patrimonio netto secondo CNDCEC** (S2 § 3.2.1, letto): voce A del passivo, meno i crediti verso soci
  per versamenti ancora dovuti (voce A dell'attivo), meno i dividendi deliberati non ancora contabilizzati, e
  senza tenere conto della riserva per operazioni di copertura dei flussi finanziari attesi (A.VII),
  qualunque sia il suo saldo. E' una definizione prudenziale alternativa a `PN = A.I + … + A.X`; nei casi
  golden `Att.A` e `A.VII` sono 0, quindi le due coincidono.
- **Patrimonio netto ≤ 0**: i quozienti con PN al denominatore (KPI 4, 12, 13, 18) non hanno significato;
  mostrare «n.s.» e un avviso, non il numero negativo. Art. 2447/2482-ter c.c. sono il vero tema.
- **Denominatore zero**: mostrare «n.d.», mai 0, mai infinito.
- **Bilancio abbreviato (art. 2435-bis, S3 letto)**: lo stato patrimoniale «comprende solo le voci
  contrassegnate nell'articolo 2424 con lettere maiuscole e con numeri romani; le voci A e D dell'attivo
  possono essere comprese nella voce CII; la voce E del passivo puo' essere compresa nella voce D; nelle voci
  CII dell'attivo e D del passivo devono essere separatamente indicati i crediti e i debiti esigibili oltre
  l'esercizio successivo». Limiti nel testo vigente: attivo 5.500.000 euro, ricavi 11.000.000 euro, 50
  dipendenti (due su tre; note di aggiornamento 335 e 340 = D.Lgs. 125/2024 e successive modifiche; decorrenza
  dei nuovi limiti `da verificare`). Conseguenze per i KPI:
  - si perdono D.12 e D.13 (KPI 10), il dettaglio D.1–D.5 (varianti finanziarie dei KPI 4, 13, 18, 19) e la
    quota entro 12 mesi dei crediti in B.III;
  - se A e D dell'attivo sono confluiti in C.II, i ratei e risconti attivi finiscono nei crediti: i KPI 1, 2, 6,
    17 restano calcolabili, ma la variante «senza risconti» del KPI 2 no;
  - se E del passivo e' confluito in D, non si sa se nella quota entro o oltre 12 mesi: `PC` diventa una stima;
  - le societa' in forma abbreviata possono iscrivere i titoli al costo, i crediti al presumibile realizzo e i
    debiti al valore nominale (stesso articolo): i valori non sono del tutto confrontabili con un bilancio
    ordinario al costo ammortizzato.
- **Micro-imprese (art. 2435-ter, S3 letto)**: limiti 220.000 euro di attivo, 440.000 euro di ricavi, 5
  dipendenti; schemi e criteri come l'abbreviato; esonero dalla nota integrativa se in calce allo stato
  patrimoniale risultano le informazioni dell'art. 2427, nn. 9 e 16; non si applica l'art. 2426, n. 11-bis
  (derivati), quindi A.VII non compare. I dettagli mancanti nello schema non sono recuperabili altrove.
- **Fondi rischi (art. 2424-bis, co. 3, S3 letto)**: coprono «perdite o debiti di natura determinata, di
  esistenza certa o probabile», indeterminati nell'ammontare o nella data: per questo non sono trattati come
  «debiti» nei KPI 18 e 19 e sono messi fra le passivita' consolidate.

## 1. Indice di Liquidita' Corrente (Current Ratio)

- **Misura**: capacita' di coprire le passivita' a breve con l'attivo realizzabile entro 12 mesi. In
  italiano anche «indice di disponibilita'».
- **Formula**: `AC / PC = (C.I + C.II.entro + C.III + C.IV + D_att + B.III.entro + A_att) / (D.entro + E)`.
- **Alternative**: (a) CNDCEC «indice di liquidita'» = (voce C esigibile entro + D attivo) / (D entro + E),
  identica salvo `B.III.entro` (S2 § 3.2, letto); (b) `C totale / D.entro` senza riclassificazione: sbagliata
  quando esistono crediti oltre 12 mesi.
- **Trattamenti**: comuni. La cassa non si sottrae.
- **Casi limite**: `PC = 0` → n.d. PN negativo non impedisce il calcolo.
- **Abbreviato/micro**: calcolabile; manca `B.III.entro`; A/D attivo ed E passivo possono essere fusi.
- **Soglie**: prassi ≥ 2 «ottimo», 1,5–2 soddisfacente, < 1 squilibrio: regole empiriche, dipendono dal
  settore, `da verificare` (S6). Unica soglia documentata: CNDCEC 2019, segnale se ≤ soglia settoriale
  (da 69,8% a 108,0%, vedi tabella al KPI 10) e solo insieme agli altri quattro indici.
- **Fonti**: S2, S3, S6.

## 2. Indice di Liquidita' Immediata (Acid Test / Quick Ratio)

- **Misura**: copertura delle passivita' a breve senza contare le rimanenze.
- **Formula**: `(AC − C.I) / PC = (LI + LD) / PC`.
- **Alternative**: (a) senza ratei e risconti attivi: `(C.II.entro + C.III + C.IV + B.III.entro) / PC`,
  piu' rigorosa perche' i risconti sono costi anticipati e non si incassano; (b) senza `B.III.entro`;
  (c) denominatore `D.entro` solo.
- **Nome**: in letteratura italiana «liquidita' immediata» indica talvolta questo indice e talvolta il
  cash ratio. Etichetta meno ambigua: «Indice di liquidita' secca (Quick Ratio / Acid Test)».
- **Trattamenti**: comuni; rimanenze escluse; ratei e risconti attivi inclusi per default (questione aperta).
- **Casi limite**: `PC = 0` → n.d.
- **Abbreviato/micro**: calcolabile con gli stessi limiti del KPI 1.
- **Soglie**: prassi ≥ 1: regola empirica, `da verificare` (S6).
- **Fonti**: S3, S6.

## 3. Indice di Liquidita' di Cassa (Cash Ratio) [gia' «Indice di Liquidita' Ciclica (Cash Ratio)»]

- **Nome**: «liquidita' ciclica» non e' un termine della letteratura a me nota; una ricerca web del 2026-12-24
  non ha restituito alcuna fonte che lo usi per un indice di bilancio (assenza di riscontro, non prova). Il cash ratio si chiama «indice di liquidita' immediata» o «di cassa» / «liquidita'
  assoluta». Poiche' il KPI 2 usa gia' «immediata», proposta: KPI 3 = «Indice di Liquidita' di Cassa (Cash
  Ratio)».
- **Misura**: quota delle passivita' a breve pagabile subito con la sola cassa.
- **Formula**: `C.IV / (D.entro + E)`.
- **Alternative**: `(C.IV + C.III) / PC` (cassa + titoli negoziabili, definizione anglosassone); denominatore
  `D.entro`.
- **Trattamenti**: nessun credito al numeratore, nemmeno entro 12 mesi; gli altri comuni.
- **Casi limite**: `PC = 0` → n.d.
- **Abbreviato/micro**: calcolabile (C.IV e' voce romana).
- **Soglie**: prassi 0,2–0,5: regola empirica, `da verificare` (S6).
- **Fonti**: S3, S6.

## 4. Indice di Indebitamento Complessivo (Mezzi di terzi / Patrimonio netto) [gia' «Indice di Indebitamento Netto (Debt to Equity)»]

- **Misura**: rapporto fra capitale di terzi e capitale proprio.
- **Formula piu' difendibile con i soli dati dello schema**: `MT / PN = (B + C + D + E) / PN`
  («quoziente di indebitamento complessivo»).
- **Chiarezza del nome**: «netto» in letteratura significa al netto delle disponibilita' liquide (posizione
  finanziaria netta, S5 `da verificare`). La formula qui sopra **non sottrae la cassa**: se il codice non la
  sottrae, l'etichetta «Netto» e' fuorviante e andrebbe tolta; se la sottrae, il KPI e'
  `(D − C.IV) / PN`, da dichiarare.
- **Alternative**: `D / PN`; `(D + E) / PN` (inverso dell'indice CNDCEC di adeguatezza patrimoniale, S2);
  debiti finanziari `(D.1 + … + D.5) / PN`; PFN / PN = `(D.1…D.5 − C.IV − titoli C.III) / PN`. Le ultime due
  richiedono il dettaglio D.1–D.5.
- **Trattamenti**: TFR e fondi inclusi in `MT`; ratei passivi inclusi; cassa non sottratta; azioni proprie
  gia' in A.X; crediti verso soci non dedotti dal PN (variante prudenziale: dedurli).
- **Casi limite**: `PN ≤ 0` → n.s./n.d. (il quoziente negativo sembrerebbe «basso indebitamento»).
- **Abbreviato/micro**: calcolabile nella forma `MT / PN`; non nelle varianti finanziarie.
- **Soglie**: nessuna legale. Prassi: equilibrio fino a circa 1–2, oltre 3–4 struttura sbilanciata: regole
  empiriche dipendenti dal settore, `da verificare` (S6).
- **Fonti**: S2, S3, S5, S6.

## 5. Indice di Indebitamento sul Totale Attivo (Debt Ratio)

- **Misura**: quota dell'attivo finanziata da terzi.
- **Formula**: `(B + C + D + E) / TA = 1 − PN / TA`.
- **Alternative**: `D / TA`; `(D + E) / TA`.
- **Trattamenti**: TFR, fondi e ratei passivi inclusi; cassa non sottratta.
- **Casi limite**: `TA = 0` → n.d. Valore > 1 significa PN negativo: e' un risultato valido e va evidenziato.
- **Abbreviato/micro**: calcolabile.
- **Soglie**: nessuna legale; dipende dal settore. `da verificare` qualsiasi valore puntuale (S6).
- **Fonti**: S3, S6.

## 6. Capitale Circolante Netto (Working Capital)

- **Misura**: margine in euro fra attivo corrente e passivita' correnti (CCN «finanziario»).
- **Formula**: `AC − PC`. Identita' di controllo: `PN + PCons − AF`.
- **Alternative**: `C totale − D.entro` (senza riclassificazione, sbagliata con crediti oltre 12 mesi);
  CCN operativo/commerciale = rimanenze + crediti commerciali − debiti commerciali (richiede C.II.1, D.7).
- **Trattamenti**: comuni. Importo, puo' essere negativo.
- **Casi limite**: nessun denominatore. Negativo = attivo fisso finanziato a breve.
- **Abbreviato/micro**: calcolabile, limiti del KPI 1.
- **Soglie**: > 0 come regola di equilibrio (regola empirica); l'entita' dipende dal settore (la grande
  distribuzione lavora con CCN negativo).
- **Fonti**: S3, S6.

## 7. Indice di Rigidita' degli Attivi

- **Misura**: peso dell'attivo fisso sul capitale investito.
- **Formula**: `AF / TA`.
- **Alternativa**: `B / TA` senza riclassificazione (ignora C.II.oltre e B.III.entro).
- **Trattamenti**: comuni. **Casi limite**: `TA = 0` → n.d. Intervallo 0–1.
- **Abbreviato/micro**: calcolabile; senza `B.III.entro`.
- **Soglie**: nessuna; dipende totalmente dal settore.
- **Fonti**: S3, S6.

## 8. Indice di Elasticita' degli Attivi

- **Misura**: peso dell'attivo corrente sul capitale investito.
- **Formula**: `AC / TA = 1 − KPI 7`. I due indici **devono sommare a 1**: test di coerenza utile.
- **Alternative**: `(C + D) / TA` senza riclassificazione; `AC / AF` (quoziente di elasticita', non
  limitato a 1).
- **Casi limite**: `TA = 0` → n.d. **Abbreviato/micro**: calcolabile. **Soglie**: nessuna, settoriale.
- **Fonti**: S3, S6.

## 9. Indice di Copertura degli Immobilizzi

- **Misura**: quanta parte dell'attivo fisso e' finanziata dal capitale proprio (quoziente primario di
  struttura, autocopertura).
- **Formula**: `PN / AF`.
- **Alternative**: `PN / B` (immobilizzazioni da schema); `(PN + PCons) / AF` (quoziente secondario: qui
  assegnato al KPI 16). **Ambiguita'**: i nomi dei KPI 9 e 16 non dicono quale dei due sia il primario; il
  riconciliatore deve controllare che non siano la stessa formula.
- **Trattamenti**: C.II.oltre al denominatore; B.III.entro escluso dal denominatore; A.X gia' in PN.
- **Casi limite**: `AF = 0` → n.d. PN negativo → valore negativo, calcolabile, da mostrare con avviso.
- **Abbreviato/micro**: calcolabile.
- **Soglie**: prassi ≥ 1 ottimo; fra 0,5 e 1 accettabile se il KPI 16 e' ≥ 1: regole empiriche,
  `da verificare` (S6).
- **Fonti**: S3, S6.

## 10. Indice Debiti Tributari/Previdenziali su Attivo

- **Definizione CNDCEC (S2 § 3.2, letto)**: «indice di indebitamento previdenziale o tributario» = rapporto
  fra indebitamento previdenziale e tributario e totale dell'attivo. Numeratore: debiti tributari (voce
  D.12) esigibili **entro e oltre** l'esercizio successivo + debiti verso istituti di previdenza e
  assistenza sociale (voce D.13) esigibili **entro e oltre**. Denominatore: totale dell'attivo dello stato
  patrimoniale art. 2424 c.c.
- **Formula**: `(D.12 + D.13) / TA`.
- **Uso nel modello CNDCEC (S2 § 3.1, letto)**: sistema gerarchico: (i) patrimonio netto negativo;
  (ii) DSCR a sei mesi < 1; (iii) solo se il DSCR non e' disponibile, superamento **congiunto di tutti e
  cinque** gli indici settoriali. Per questo indice il segnale scatta con valori ≥ soglia. Un solo indice
  oltre soglia non e' un segnale di crisi.
- **Soglie settoriali CNDCEC 2019** (S2, tabella «Soglie di allerta» a pag. 18, letta dalla pagina
  renderizzata; valori in percentuale):

| Settore | Oneri fin./ricavi | PN/debiti totali | Liquidita' a breve | Cash flow/attivo | Prev.+trib./attivo |
|---|---:|---:|---:|---:|---:|
| (A) Agricoltura, silvicoltura, pesca | 2,8% | 9,4% | 92,1% | 0,3% | 5,6% |
| (B) Estrazione, (C) Manifattura, (D) Produzione energia/gas | 3,0% | 7,6% | 93,7% | 0,5% | 4,9% |
| (E) Acqua, reti fognarie, rifiuti; (D) Trasmissione energia/gas | 2,6% | 6,7% | 84,2% | 1,9% | 6,5% |
| (F41) Costruzione di edifici | 3,8% | 4,9% | 108,0% | 0,4% | 3,8% |
| (F42) Ingegneria civile, (F43) Costruzioni specializzate | 2,8% | 5,3% | 101,1% | 1,4% | 5,3% |
| (G45) Autoveicoli, (G46) Ingrosso, (D) Distribuzione energia/gas | 2,1% | 6,3% | 101,4% | 0,6% | 2,9% |
| (G47) Dettaglio, (I56) Bar e ristoranti | 1,5% | 4,2% | 89,8% | 1,0% | 7,8% |
| (H) Trasporto e magazzinaggio, (I55) Hotel | 1,5% | 4,1% | 86,0% | 1,4% | 10,2% |
| (JMN) Servizi alle imprese | 1,8% | 5,2% | 95,4% | 1,7% | 11,9% |
| (PQRS) Servizi alle persone | 2,7% | 2,3% | 69,8% | 0,5% | 14,6% |

- **Stato giuridico attuale**: gli indici CNDCEC erano previsti dall'art. 13, co. 2, del CCII (D.Lgs.
  14/2019) nel testo originario (cosi' il titolo di S2). Il D.Lgs. 17 giugno 2022, n. 83 (GU n. 152 del
  1-7-2022, **in vigore dal 15/07/2022**, S1) con l'art. 6 ha **sostituito l'intero Titolo II della Parte
  prima** del CCII con il nuovo «Titolo II (Composizione negoziata della crisi, piattaforma unica nazionale,
  concordato semplificato e segnalazioni per la anticipata emersione della crisi)»: l'art. 13 oggi riguarda
  la piattaforma telematica e il test pratico, non piu' gli indici. Il sistema di allerta con indici di
  bilancio e OCRI non esiste piu' nel codice. Che il decreto ministeriale di approvazione degli indici non
  sia mai stato emanato: `da verificare`.
- **Che cosa prevede oggi il codice** (testo introdotto dal D.Lgs. 83/2022, letto in S1; modifiche
  successive `da verificare`):
  - art. 3, co. 4, CCII, segnali per la previsione della crisi: (a) debiti per retribuzioni scaduti da
    almeno 30 giorni pari a oltre la meta' dell'ammontare complessivo mensile delle retribuzioni; (b) debiti
    verso fornitori scaduti da almeno 90 giorni di ammontare superiore a quello dei debiti non scaduti;
    (c) esposizioni verso banche e intermediari scadute da piu' di 60 giorni, o oltre il limite degli
    affidamenti da almeno 60 giorni, pari ad almeno il 5% del totale delle esposizioni; (d) una o piu' delle
    esposizioni dell'art. 25-novies, co. 1;
  - art. 25-novies, co. 1, segnalazioni dei creditori pubblici qualificati: INPS, ritardo di oltre 90 giorni
    nel versamento di contributi superiori al 30% di quelli dovuti nell'anno precedente e a 15.000 euro
    (imprese con lavoratori subordinati e parasubordinati) o a 5.000 euro (imprese senza); INAIL, premi
    scaduti da oltre 90 giorni superiori a 5.000 euro; Agenzia delle entrate, debito IVA scaduto e non versato
    risultante dalle liquidazioni periodiche superiore a 5.000 euro; Agenzia delle entrate-Riscossione,
    crediti affidati scaduti da oltre 90 giorni superiori a 100.000 euro (imprese individuali), 200.000 euro
    (societa' di persone), 500.000 euro (altre societa').
  Sono tutte soglie su **debiti scaduti**, in euro o in rapporto ad altre grandezze: nessuna e' un rapporto
  sul totale attivo e nessuna e' calcolabile dallo stato patrimoniale.
- **Conseguenza per l'app**: l'etichetta «KPI della legge sulla crisi» e' da correggere: e' un indice di
  un documento professionale del 2019 mai divenuto obbligo, non una soglia di legge vigente. D.12 e D.13
  comprendono anche debiti non scaduti, quindi l'indice non misura lo scaduto.
- **Trattamenti**: quote entro **e** oltre 12 mesi (rateizzazioni comprese); denominatore totale attivo
  lordo dello schema; nessun altro debito.
- **Casi limite**: `TA = 0` → n.d. D.12/D.13 mancanti → n.d., non 0.
- **Abbreviato/micro**: **non calcolabile dallo schema** (D.12 e D.13 sono numeri arabi). S2 § 3.3 tratta le
  imprese che non adottano gli schemi artt. 2424–2425 (non letto).
- **Fonti**: S1, S2, S7, S8.

## 11. Patrimonio Netto Tangibile

- **Misura**: patrimonio netto al netto degli attivi immateriali (tangible net worth), usato nei covenant.
- **Formula**: `PN − B.I`.
- **Alternative**: sottrarre anche `Att.A` (crediti verso soci), le imposte anticipate (C.II.5-ter) o il solo
  avviamento (B.I.5): richiedono dettagli non sempre disponibili.
- **Trattamenti**: azioni proprie gia' dedotte in A.X (non sottrarle di nuovo); TFR, fondi, ratei non
  rilevano.
- **Casi limite**: importo, puo' essere negativo anche con PN positivo. Nessun denominatore.
- **Abbreviato/micro**: calcolabile (B.I e' voce romana).
- **Soglie**: nessuna generale; solo contrattuali.
- **Fonti**: S3, S6.

## 12. Moltiplicatore del Capitale Proprio (Leva finanziaria, Totale attivo / PN) [gia' «Moltiplicatore di Equita'»]

- **Misura**: leva finanziaria della scomposizione DuPont.
- **Formula**: `TA / PN = 1 + KPI 4` (identita' di controllo, vale solo se KPI 4 = `MT / PN`).
- **Alternative**: valori medi di inizio e fine esercizio (richiede due bilanci). Traduzione corretta:
  «moltiplicatore del capitale proprio» o «leva finanziaria»; «equita'» e' un calco improprio di *equity*.
- **Casi limite**: `PN ≤ 0` → n.s./n.d. Minimo teorico 1.
- **Abbreviato/micro**: calcolabile. **Soglie**: nessuna legale; settoriale.
- **Fonti**: S3, S6.

## 13. Debiti Finanziari oltre 12 mesi su Patrimonio Netto [gia' «Indebitamento a Lungo Termine su Equita'»]

> Nel codice il numeratore sono i soli debiti **finanziari** oltre 12 mesi (pos. 70–74, 77, 78); acconti e
> fornitori oltre 12 mesi e le quote oltre di D.12–D.14 sono esclusi di proposito. Vedi «Decisioni» in fondo.

- **Misura**: debiti con scadenza oltre 12 mesi rispetto al capitale proprio.
- **Formula**: `D.oltre / PN`.
- **Alternative**: `(B + C + D.oltre) / PN` (passivita' consolidate / mezzi propri, comune nei manuali
  italiani); `(D.oltre + C) / PN`; solo debiti finanziari oltre 12 mesi (richiede D.1–D.5). **Ambiguita'
  rilevante**: TFR e fondi dentro o fuori.
- **Trattamenti**: TFR e fondi esclusi nella formula principale; cassa non sottratta.
- **Casi limite**: `PN ≤ 0` → n.s./n.d.
- **Abbreviato/micro**: calcolabile (D oltre 12 mesi e' indicato).
- **Soglie**: nessuna documentata. **Fonti**: S3, S6.

## 14. Incidenza delle Attivita' Immateriali

- **Formula**: `B.I / TA`. Misura il peso degli intangibili iscritti (avviamento, sviluppo, marchi).
- **Alternative**: `B.I / B`; `B.I / PN`.
- **Casi limite**: `TA = 0` → n.d. **Abbreviato/micro**: calcolabile. **Soglie**: nessuna.
- **Fonti**: S3; OIC 24 (S4, `da verificare`).

## 15. Incidenza delle Attivita' Finanziarie

- **Formula**: `(B.III + C.III) / TA`: le due classi che lo schema chiama attivita' finanziarie.
- **Alternative**: solo `B.III / TA`; includere `C.IV`; escludere i crediti di B.III.
- **Trattamenti**: `B.III` per intero, compresa la quota crediti entro 12 mesi; cassa esclusa.
- **Casi limite**: `TA = 0` → n.d. **Abbreviato/micro**: calcolabile. **Soglie**: nessuna.
- **Fonti**: S3; OIC 20, 21 (S4, `da verificare`).

## 16. Copertura Attivita' Non Correnti

- **Misura**: copertura dell'attivo fisso con fonti durevoli (quoziente secondario di struttura).
- **Formula**: `(PN + B + C + D.oltre + E.oltre) / AF = (TA − PC) / AF`. `E.oltre` e' la parte dei ratei e
  risconti passivi oltre 12 mesi: vale zero se il campo facoltativo non e' compilato.
- **Alternative**: `(PN + D.oltre) / AF` senza TFR e fondi; denominatore `B`; il quoziente primario (KPI 9).
- **Relazione di controllo**: KPI 16 ≥ 1 se e solo se KPI 6 ≥ 0.
- **Casi limite**: `AF = 0` → n.d. PN negativo: calcolabile.
- **Abbreviato/micro**: calcolabile.
- **Soglie**: ≥ 1 e' la regola classica di equilibrio strutturale (regola empirica, `da verificare` S6).
- **Fonti**: S3, S6.

## 17. Incidenza del Capitale Circolante Netto

- **Formula**: `(AC − PC) / TA = KPI 6 / TA`.
- **Alternative**: CCN / ricavi (richiede il conto economico); CCN non riclassificato.
- **Casi limite**: `TA = 0` → n.d.; puo' essere negativo. **Abbreviato/micro**: calcolabile.
- **Soglie**: nessuna documentata. **Fonti**: S3, S6.

## 18. Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Patrimonio Netto [gia' «Indebitamento Netto (escl. TFR)»]

- **Misura**: quanto pesano i debiti e i ratei e risconti passivi rispetto ai mezzi propri. Rapporto (numero
  puro).
- **Formula**: `(D.entro + D.oltre + E) / PN`. Nel codice: posizioni 70–88 con le relative quote (`70.CL`–`72.CL`,
  `85.NCL`–`87.NCL`, `88.NCA`) = `positions::DEBTS_AND_ACCRUALS`, diviso il patrimonio netto.
- **Trattamenti**: fondi per rischi e oneri (B) e TFR (C) **esclusi**; ratei e risconti passivi (E) **inclusi**;
  debiti entro e oltre 12 mesi inclusi; nessuna sottrazione di cassa (il nome non dice piu' «netto»).
- **Origine della definizione**: «debiti totali» = voce D + voce E e' la definizione del documento CNDCEC 2019
  (S2 § 3.2, letto); il KPI 18 e' l'inverso dell'indice CNDCEC di adeguatezza patrimoniale, che pero' deduce dal
  PN i crediti verso soci e i dividendi deliberati (qui il PN e' A.I–A.X senza rettifiche).
- **Casi limite**: `PN ≤ 0` → «n.s.» con il testo «Patrimonio netto negativo o nullo: indice non
  significativo».
- **Abbreviato/micro**: calcolabile (se E e' compresa in D il risultato non cambia).
- **Soglie**: nessuna legale. Riferimento storico CNDCEC 2019 sull'inverso (PN / debiti totali): segnale se ≤
  soglia settoriale, da 2,3% a 9,4% (tabella al KPI 10).
- **Decisione e reversibilita'**: definizione decisa il 24/12/2026 in assenza del titolare. Per riportare i
  fondi nel numeratore: aggiungere `positions::PROVISIONS` a `DEBTS_AND_ACCRUALS` e `Pas.B` in
  `tests/golden/recompute_18_19.py`, poi rieseguire lo script.
- **Alternativa considerata (superata)**: la prima derivazione, fatta dal solo nome «Indebitamento Netto (escl.
  TFR)», leggeva un importo in euro `D.entro + D.oltre − C.IV` (debiti al netto della cassa). Altre letture
  esaminate: `D` lordo; `D + E − C.IV`; `B + D + E` (formula del codice prima della revisione, senza fonte);
  posizione finanziaria netta con D.1–D.5 (S5 `da verificare`).
- **Fonti**: S2, S3, S5.

## 19. Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Totale Attivo [gia' «Indice di Indebitamento (escl. TFR)»]

- **Misura**: quota del totale attivo finanziata da debiti e ratei e risconti passivi. Rapporto (numero puro).
- **Formula**: `(D.entro + D.oltre + E) / Totale attivo`. Stesso numeratore del KPI 18
  (`positions::DEBTS_AND_ACCRUALS`), denominatore il totale attivo.
- **Trattamenti**: come il KPI 18 (fondi e TFR esclusi, ratei e risconti passivi inclusi).
- **Coerenza**: KPI 19 ≤ KPI 5, perche' il KPI 5 ha al numeratore anche fondi e TFR; KPI 18 = KPI 19 × KPI 12
  quando PN > 0.
- **Casi limite**: totale attivo = 0 → «n.d.». Con PN negativo il valore e' calcolato e supera 1.
- **Abbreviato/micro**: calcolabile.
- **Soglie**: nessuna legale.
- **Decisione e reversibilita'**: come il KPI 18.
- **Alternativa considerata (superata)**: la prima derivazione, fatta dal solo nome, leggeva `(D.entro +
  D.oltre) / PN`. Altre letture esaminate: `(B + D + E) / Totale attivo` (formula del codice prima della
  revisione); `D / Totale attivo`.
- **Fonti**: S2, S3.

## Implementazione nel codice e decisioni reversibili (24/12/2026)

Questa sezione descrive che cosa calcola il codice dopo la revisione delle formule (`src/app_logic/positions.rs`,
`calculator.rs`) e dove si discosta dalle definizioni sopra. Le decisioni sono state prese in assenza del
titolare e sono tutte reversibili; per ognuna e' indicato come tornare indietro.

### Aggregati (unica fonte: `positions.rs`)

- **Attivo corrente (AC)** = C.I + C.II entro 12 mesi + C.III + C.IV + ratei e risconti attivi (pos. 51) +
  crediti immobilizzati B.III.2 entro 12 mesi (`B3.2`) + crediti verso soci gia' richiamati (`A.RICH`).
- **Attivo fisso (AF)** = B.I + B.II + B.III senza `B3.2` + crediti C.II oltre 12 mesi + quota oltre l'esercizio
  successivo dei ratei e risconti attivi (`51.NCA`, facoltativa) + crediti verso soci non richiamati (`A.NRICH`).
- **Passivita' correnti (PC)** = debiti entro 12 mesi (comprese le quote entro di D.1–D.3: `70.CL`, `71.CL`,
  `72.CL`) + ratei e risconti passivi (pos. 88).
- **Passivita' consolidate (PCons)** = fondi (B, compreso B.3) + TFR + tutti i debiti oltre 12 mesi (comprese
  le quote oltre di D.12–D.14: `85.NCL`, `86.NCL`, `87.NCL`) + quota oltre dei ratei e risconti passivi
  (`88.NCA`, facoltativa). **Fondi e TFR sono considerati interamente oltre 12 mesi.**
- **Patrimonio netto** = A.I–A.IX con il segno digitato, meno il valore assoluto di A.X (riserva negativa per
  azioni proprie): il segno di A.X e' normalizzato e l'utente viene avvisato.
- AC + AF = totale attivo; PC + PCons = mezzi di terzi; la quadratura usa esattamente questi totali. Ogni
  campo del modulo appartiene a uno e un solo aggregato (test `rendered_positions_are_exactly_the_union_of_the_aggregates`,
  `each_position_is_counted_in_exactly_one_class`).

### Decisioni

| KPI / tema | Che cosa fa il codice | Come tornare indietro |
|---|---|---|
| 1, 6, 8, 17 | Ratei e risconti attivi nell'attivo corrente; quote oltre l'esercizio successivo in campi facoltativi (`51.NCA`, `88.NCA`), fuori dagli indici di liquidita' | Togliere `51` da `CURRENT_ASSETS` (sconsigliato: asimmetria con la pos. 88) |
| 2 Quick ratio | Numeratore = C.II entro senza imposte anticipate (pos. 44) + `B3.2` + `A.RICH` + C.III + C.IV. **Ratei e risconti attivi esclusi**: non si trasformano in incassi. Il valore golden principale li include: resta aperto (test ignorato `golden_quick_ratio_with_accruals_in_the_numerator_is_an_open_question`); il codice coincide con l'alternativa golden «senza ratei e risconti attivi (D) al numeratore» (test `quick_ratio_matches_documented_alternative`) | Aggiungere `51` a `LIQUID_ASSETS` |
| 9 Copertura immobilizzi | Denominatore = attivo fisso AF (come KPI 7 e 16) | Usare `NET_FIXED_ASSETS` (B di schema) in `calculate_fixed_asset_coverage_ratio` |
| 13 Debiti finanziari oltre 12 mesi / PN | Numeratore = D.1, D.2, D.3, D.4, D.5, D.8 e debiti verso imprese del gruppo oltre 12 mesi (pos. 70–74, 77, 78). **Acconti (75) e fornitori (76) oltre 12 mesi sono esclusi di proposito**: non sono debito finanziario. Anche fondi, TFR e le quote oltre di D.12–D.14 sono esclusi. I casi golden caricano D.oltre nella pos. 73 e quindi non distinguono le due letture | Aggiungere `75`, `76` (ed eventualmente `85.NCL`–`87.NCL`) a `LONG_TERM_DEBT` |
| 16 Copertura attivo fisso | (PN + fondi + TFR + tutti i debiti oltre 12 mesi) / AF, con la nota «fondi e TFR considerati interamente oltre 12 mesi». Vale KPI 16 ≥ 1 ⇔ CCN ≥ 0 | — |
| 18 | **(D + E) / PN**: debiti piu' ratei e risconti passivi, senza fondi e TFR (pos. 70–88 e relative quote). E' l'inverso dell'indice CNDCEC 2019 di adeguatezza patrimoniale. n.s. se PN ≤ 0 | Aggiungere le pos. 67–69 e `B.3` (`positions::PROVISIONS`) a `DEBTS_AND_ACCRUALS`; aggiungere `Pas.B` in `tests/golden/recompute_18_19.py` e rieseguirlo |
| 19 | **(D + E) / Totale attivo**, stesso numeratore | Come sopra |
| Crediti verso soci (Attivo A) | Due campi: parte richiamata → attivo corrente; parte non richiamata → attivo fisso | Spostare `A.NRICH` in deduzione del PN (criterio CNDCEC) |
| PN ≤ 0 | KPI 4, 12, 13, 18: «n.s.» con il testo «Patrimonio netto negativo o nullo: indice non significativo»; KPI 5, 9, 16: valore con avviso «Patrimonio netto negativo» | — |
| Denominatore nullo o negativo | «n.d.» con il motivo; mai 0, mai infinito | — |
| Soglie | I campi `rule_of_thumb_unsourced` e `interpretation_notes` non hanno fonte e non sono mostrati; il test `unsourced_thresholds_are_not_rendered_by_any_template` (`src/app_logic/kpi_config.rs`) legge `templates/select_kpi.html`, `input.html` e `results.html` con `include_str!` e fallisce se uno di essi usa questi campi | — |
| Indici CNDCEC 2019 | `cndcec_2019_index` vero solo per il KPI 10; testo storico in `CNDCEC_2019_NOTE`; il flag non e' mostrato | — |

### Bilancio abbreviato (art. 2435-bis) e micro (art. 2435-ter)

Non c'e' una modalita' dedicata: **il bilancio abbreviato non e' pienamente supportato**. Si possono inserire i
totali di ciascuna voce in una posizione qualsiasi della voce stessa. KPI interessati:

- **KPI 10**: D.12 e D.13 non sono esposti nell'abbreviato. Se nessuno dei campi 85, `85.NCL`, 86, `86.NCL` e'
  compilato il risultato e' «n.d.» (non 0). Inserire 0 se i debiti sono davvero nulli. Per tornare indietro:
  in `validators.rs` reinserire 0,0 per i campi vuoti.
- **KPI 1, 2, 6, 8, 17**: se i ratei e risconti attivi sono compresi in C.II e quelli passivi in D (facolta'
  dell'art. 2435-bis), finiscono tra crediti e debiti: il quick ratio risulta piu' alto, perche' i risconti
  attivi entrano nel numeratore.
- **KPI 2, 15**: senza il dettaglio di C.II (imposte anticipate) e di B.III (crediti immobilizzati entro 12
  mesi) la riclassificazione e' approssimata.
- **KPI 13**: l'abbreviato indica solo il totale dei debiti oltre 12 mesi, non la loro natura: il risultato
  dipende dalla posizione in cui si inserisce l'importo (73 = finanziario, 76 = fornitori).
