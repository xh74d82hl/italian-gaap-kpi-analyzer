# Testi di interpretazione dei 19 KPI

Generato il 24/12/2026. Sostituisce i campi `rule_of_thumb_unsourced` e `interpretation_notes` di
`src/app_logic/kpi_config.rs`, che non hanno fonte. I testi pronti per l'app sono in
`docs/kpi/interpretation.json` (stesse chiavi di `kpi_config.rs`). Le formule sono quelle della sezione
«Implementazione nel codice e decisioni reversibili» di `docs/kpi/definitions.md`.

## Regole seguite

- Un numero compare solo se e' contenuto in una fonte aperta il 24/12/2026 e citata qui sotto.
- Nessuna soglia e' una regola di legge. Le sole soglie numeriche riportate sono quelle del documento
  CNDCEC 2019 (S1): prassi professionale, distinta per settore, nata per un sistema di allerta che non e' mai
  entrato in vigore e che il D.Lgs. 83/2022 ha sostituito nel codice della crisi (S4). Valgono come riferimento storico.
- Le frasi su «1» nei KPI 5, 12 e 16 sono identita' aritmetiche della formula (attivo = passivo), non soglie.
- La dipendenza dal settore e' sempre un ragionamento dell'estensore, salvo dove e' indicato «dato della fonte».
- Perche' gli indicatori contano: art. 2428, co. 2, c.c. (S2) chiede nella relazione sulla gestione «gli
  indicatori di risultato finanziari»; art. 2086, co. 2, c.c. (S3) chiede assetti adeguati «anche in funzione
  della rilevazione tempestiva della crisi». Nessuna delle due norme fissa valori.

## Fonti

| Id | Riferimento | URL | Consultata | Stato | Natura | Citazione | Note |
|---|---|---|---|---|---|---|---|
| S1 | CNDCEC, «Crisi d'impresa. Gli indici dell'allerta», ex art. 13, co. 2, Codice della crisi e dell'insolvenza, 20 ottobre 2019, copia del sito CNDCEC, 50 pagine (il testo reca «Bozza del 19 ottobre 2019»; approvazione con decreto ministeriale non riscontrata): § 3.1.3 pagg. 17-18, § 3.2.3 pag. 21, tabella «Soglie di allerta» pagg. 18 e 42, verso dei segnali pag. 42 | <https://commercialisti.it/documents/20182/1236821/codice+crisi_definizioni+indici+(ott+2019).pdf/2072f95c-22a2-41e1-bd2f-7e7c7153ed84> | 2026-12-24 | **aperta** (verificata) | prassi professionale (sistema di allerta mai entrato in vigore e non piu' nel codice, vedi S4) | «Questi 5 indici hanno significato se contemporaneamente utilizzati, fornendo ciascuno, ove isolatamente considerato, solo viste parziali di eventuali indizi di crisi.» | Tabella delle soglie: immagine nel § 3.1.3, testo nell'appendice (pag. 42 della copia CNDCEC), dove e' scritto anche il verso di ciascun segnale. Formule nel § 3.2.3. Copia del sito CNDCEC; la copia di terzi usata dall'estensore (cdn.fallcoweb.it, 43 pagine, senza copertina e nota in premessa) ha la stessa tabella. |
| S2 | Codice civile (R.D. 16 marzo 1942, n. 262), art. 2428 «Relazione sulla gestione», co. 2, testo vigente su Normattiva (articolo in vigore dal 1/1/2016; atto aggiornato al 15/12/2026) | <https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:regio.decreto:1942-03-16;262:2~art2428> | 2026-12-24 | **aperta** | normativa (nessuna soglia numerica) | «gli indicatori di risultato finanziari e, se del caso, quelli non finanziari pertinenti all'attività specifica della società» | Spiega perche' gli indicatori contano; non fissa valori. |
| S3 | Codice civile (R.D. 16 marzo 1942, n. 262), art. 2086 «Gestione dell'impresa», co. 2, testo vigente su Normattiva | <https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:regio.decreto:1942-03-16;262:2~art2086> | 2026-12-24 | **aperta** | normativa (nessuna soglia numerica) | «un assetto organizzativo, amministrativo e contabile adeguato alla natura e alle dimensioni dell'impresa, anche in funzione della rilevazione tempestiva della crisi dell'impresa e della perdita della continuità aziendale» | Spiega perche' gli indicatori contano; non fissa valori. |
| S4 | D.Lgs. 17 giugno 2022, n. 83, «Modifiche al codice della crisi d'impresa e dell'insolvenza di cui al decreto legislativo 12 gennaio 2019, n. 14», GU Serie Generale n. 152 del 01-07-2022, art. 6 (sostituisce il Titolo II della Parte Prima del codice della crisi) | <https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:decreto.legislativo:2022-06-17;83~art6> | 2026-12-24 | **aperta** (frontespizio in GU; art. 6 letto su Normattiva) | normativa (nessuna soglia di bilancio) | «Entrata in vigore del provvedimento: 15/07/2022» | Art. 6, co. 1, letto su Normattiva il 24/12/2026 (vedi «Verifica delle fonti»): sostituisce l'intero Titolo II della Parte Prima del CCII. |
| S5 | CNDCEC, «La relazione sulla gestione dei bilanci d'esercizio alla luce delle novità introdotte dal D.Lgs. 32/2007», Roma, 14 gennaio 2009, 31 pagine: pagg. 18-20 (indicatori di solidità), 23 (stato patrimoniale finanziario) e 24-25 (indicatori di solvibilità) | <https://www.odcec.roma.it/storage/media/attachments/170_Relazione%20Bilancio1.pdf> | 2026-12-24 | **aperta** | prassi professionale (definizioni; nessuna soglia numerica nelle pagine lette) | «non esistono indicatori o valori generalmente accettati che siano in grado di accertare in modo assoluto se la società risulta sottocapitalizzata; ciascun caso deve essere studiato separatamente in funzione di taluni fattori caratteristici, quali: il settore operativo, le dimensioni della società, la credibilità creditizia, le possibilità di intervento dei soci nonché la storia e l'esperienza della struttura aziendale» | La citazione sta a cavallo delle pagg. 18-19. Definisce quoziente di disponibilita', quoziente di tesoreria, quozienti primario e secondario di struttura, quoziente di indebitamento complessivo. Copia ospitata dal sito di un Ordine territoriale. Lette solo le pagine indicate. |
| S6 | Non aperte in questa sessione: art. 3 CCII (D.Lgs. 14/2019) su Normattiva; principi contabili OIC; statistiche settoriali Banca d'Italia, Cerved, ISTAT; glossario Borsa Italiana; manuali e dispense universitarie di analisi di bilancio | - | 2026-12-24 | **non aperta** | - | - | Nessun numero dei testi dipende da queste fonti; due frasi generali si' (vedi «Verifica delle fonti»). Le soglie di manuale (per esempio i valori «di equilibrio» dei quozienti di liquidita' e di struttura) non sono riportate perche' nessuna fonte che le contenga e' stata aperta. |

### Verifica delle fonti (2026-12-24)

Verifica indipendente: ogni fonte e' stata riaperta e scaricata di nuovo, senza usare i file dell'estensore.

- **S1 — Verifica (2026-12-24): corretto.** Il documento esiste con quel titolo e quell'ente. URL: copia di
  terzi (cdn.fallcoweb.it, 43 pagine) → copia del sito CNDCEC (commercialisti.it, 50 pagine: copertina
  «20 ottobre 2019», sommario, «Nota in premessa»). Le due copie hanno la stessa tabella (10 righe × 5
  colonne, confrontate) e lo stesso testo dei §§ 3.1.3 e 3.2.3. Citazione «Questi 5 indici hanno
  significato…»: letterale (pag. 18 della copia CNDCEC, pag. 11 della copia di terzi). Citazione «superare
  n-1 soglie su n indici non assume la rilevanza richiesta dalla norma»: letterale (pag. 14 / pag. 8).
  Corretto: «Il testo letto non dice in modo esplicito il verso del superamento» → il documento lo dice,
  nell'appendice sotto la tabella (pag. 42 / pag. 36), vedi sotto. Corretto: «tabella pag. 12» → l'immagine
  e' a pag. 18 della copia CNDCEC (pag. 12 di quella di terzi) e la stessa tabella, come testo, a pag. 42 (pag. 36).
  Stato: anche la copia del sito CNDCEC reca in testa al testo «BOZZA DEL 19 OTTOBRE 2019» e la nota in
  premessa parla di «documenti, ancora in lavorazione»; e' la versione pubblicata dal CNDCEC, non un testo
  approvato dal ministero. Approvazione ministeriale: l'art. 13, co. 2, CCII (testo originario, citato nel
  documento) prevedeva «Gli indici elaborati sono approvati con decreto del Ministero dello sviluppo
  economico». Nessun decreto trovato. Fonte secondaria aperta: A. Quagli, «Sulla necessaria rimodulazione nel
  Codice della crisi degli indicatori e indici della crisi», Ristrutturazioni Aziendali, 28 agosto 2021
  (<https://ristrutturazioniaziendali.ilcaso.it/uploads/admin_files/quagli-28-08-21-RA-3fdd6.pdf>): «non vi è
  mai stata l'approvazione da parte del MISE». L'assenza di un decreto fra agosto 2021 e luglio 2022 non e'
  dimostrabile con una fonte primaria: `da verificare`.
- **S2 — Verifica (2026-12-24): confermato.** Aperto su Normattiva con `!vig=2026-12-24`: art. 2428, testo
  in vigore dal 1/1/2016, atto con ultimo aggiornamento pubblicato il 15/12/2026; la citazione e' letterale, nel
  secondo comma; nessun valore numerico. Aggiunta al riferimento la data di vigenza dell'articolo. Fonte ufficiale.
- **S3 — Verifica (2026-12-24): confermato.** Aperto su Normattiva con `!vig=2026-12-24`: art. 2086
  «Gestione dell'impresa», testo in vigore dal 16/3/2019; la citazione e' letterale, nel secondo comma;
  nessun valore numerico. Fonte ufficiale.
- **S4 — Verifica (2026-12-24): corretto.** Frontespizio in Gazzetta Ufficiale riaperto: titolo, GU n. 152
  del 01-07-2022 ed «Entrata in vigore del provvedimento: 15/07/2022» confermati. Letto in piu' l'art. 6 su
  Normattiva (<https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:decreto.legislativo:2022-06-17;83~art6>,
  in vigore dal 15-7-2022): «Il titolo II della parte prima del decreto legislativo 12 gennaio 2019, n. 14, è
  sostituito dal seguente: «Titolo II (Composizione negoziata della crisi, piattaforma unica nazionale,
  concordato semplificato e segnalazioni per la anticipata emersione della crisi)». Art. 13 CCII oggi
  (Normattiva, `!vig=2026-12-24`, testo in vigore dal 28-9-2024): «Art. 13 (Istituzione della piattaforma
  telematica nazionale e nomina dell'esperto) 1. È istituita una piattaforma telematica nazionale accessibile
  agli imprenditori iscritti nel registro delle imprese attraverso il sito istituzionale di ciascuna camera di
  commercio, industria, artigianato e agricoltura.» Nel testo di oggi le parole «indici», «indicatori», «soglia» e
  «allerta» non compaiono e il CNDCEC non ha alcun compito di elaborarli. Lo stesso articolo con
  `!vig=2019-03-01` e con `!vig=2022-07-14` riporta «Testo in vigore al: 14-7-2022 — Art. 13 NON ANCORA ESISTENTE O VIGENTE»; con
  `!vig=2022-07-15` riporta gia' il testo sulla piattaforma («in vigore dal: 15-7-2022 al: 27-9-2024»).
  Quindi l'art. 13 originario non e' mai entrato in vigore. Corretto nei testi: «allerta abrogata dal
  D.Lgs. 83/2022» → «allerta mai entrata in vigore: sostituita dal D.Lgs. 83/2022». URL del riferimento: frontespizio in Gazzetta Ufficiale → art. 6 su
  Normattiva, che contiene la sostituzione.
- **S5 — Verifica (2026-12-24): confermato** il documento, **declassato** l'uso in quattro KPI. PDF riaperto:
  CNDCEC, titolo e «Roma, 14 gennaio 2009» in copertina, 31 pagine. La citazione e' letterale: comincia in
  fondo a pag. 18 («…si deve considerare che non esistono indicatori o valori generalmente») e prosegue a
  pag. 19. Riguarda la sottocapitalizzazione, non tutti gli indici. Copia ospitata da un Ordine territoriale
  (odcec.roma.it); l'indirizzo CNDCEC citato da un documento IRDCEC del 2009
  (`http://www.cndcec.it/PORTAL/Documenti/3283_tnowuzybmn.pdf`) non risponde piu', quindi il confronto con la
  copia ufficiale non e' stato possibile. Rilette le pagg. 19-20 e 23-25: definiscono attivo fisso, attivo
  corrente e passivita' consolidate (KPI 7, 8), margine e quoziente di disponibilita' (KPI 1, 6, 17), quoziente
  di tesoreria (KPI 2), quozienti primario e secondario di struttura (KPI 9, 16), quoziente di indebitamento
  complessivo (KPI 4) e finanziario (KPI 13: il numeratore S5 sono gli
  importi ottenuti a titolo di finanziamento, senza distinzione di scadenza); nessuna soglia numerica.
  Non definiscono gli indici dei KPI 3, 5, 12 e 19: S5 tolta dalle fonti di questi quattro. Differenze di
  formula: nel quoziente di tesoreria S5 comprende i ratei attivi e non toglie le imposte anticipate; l'app li
  esclude entrambi. S5 mette tutti i crediti verso soci nell'attivo corrente; l'app solo la parte richiamata.
- **S6 — Verifica (2026-12-24): corretto.** Restano non aperte e nessun numero ne dipende. «Nessuna affermazione dei
  testi dipende da queste fonti» → due frasi poggiano sui principi contabili OIC, non aperti: i beni in leasing o
  in affitto «di norma non sono nell'attivo» (KPI 7) e gli intangibili generati internamente «spesso non sono
  iscritti in bilancio» (KPI 14). Sono nozioni correnti, formulate con cautela e senza numeri: lasciate, `da verificare`.

### Tabella «Soglie di allerta» del documento CNDCEC 2019 (S1)

Trascritta dal verificatore il 24/12/2026 dalla pagina renderizzata (`pdftoppm -r 150`, immagine del
§ 3.1.3, pag. 18 della copia CNDCEC e pag. 12 di quella di terzi) e confrontata con la stessa tabella presente come testo nell'appendice (pag. 42 della copia CNDCEC,
pag. 36 della copia di terzi): i 50 valori coincidono. Valori in percentuale, con il punto decimale
nell'originale.

| Settore | Oneri finanziari / ricavi % | Patrimonio netto / debiti totali % | Liquidita' a breve termine (attivita' a breve / passivita' a breve) % | Cash flow / attivo % | (Indebitamento previdenziale + tributario) / attivo % |
|---|---:|---:|---:|---:|---:|
| (A) Agricoltura, silvicoltura e pesca | 2,8 | 9,4 | 92,1 | 0,3 | 5,6 |
| (B) Estrazione, (C) Manifattura, (D) Prod. energia/gas | 3,0 | 7,6 | 93,7 | 0,5 | 4,9 |
| (E) Forn. acqua, reti fognarie, rifiuti, (D) Trasm. energia/gas | 2,6 | 6,7 | 84,2 | 1,9 | 6,5 |
| (F41) Costruzione di edifici | 3,8 | 4,9 | 108,0 | 0,4 | 3,8 |
| (F42) Ingegneria civile, (F43) Costr. specializzate | 2,8 | 5,3 | 101,1 | 1,4 | 5,3 |
| (G45) Comm. ingrosso e dett. autoveicoli, (G46) Comm. ingrosso, (D) Distrib. energia/gas | 2,1 | 6,3 | 101,4 | 0,6 | 2,9 |
| (G47) Comm. dettaglio, (I56) Bar e ristoranti | 1,5 | 4,2 | 89,8 | 1,0 | 7,8 |
| (H) Trasporto e magazzinaggio, (I55) Hotel | 1,5 | 4,1 | 86,0 | 1,4 | 10,2 |
| (JMN) Servizi alle imprese | 1,8 | 5,2 | 95,4 | 1,7 | 11,9 |
| (PQRS) Servizi alle persone | 2,7 | 2,3 | 69,8 | 0,5 | 14,6 |

Confronto con i tre testi di soglia del JSON: le 30 cifre usate (colonne 2, 3 e 5) coincidono con la
tabella, settore per settore, con il segno di percentuale. Nessuna differenza.

Verso dei segnali, scritto nel documento sotto la tabella dell'appendice: «ONERI FINANZIARI / RICAVI: si
accende il segnale in caso di valori maggiori o uguali al valore soglia; PAT. NETTO / DEBITI TOTALI: si
accende il segnale in caso di valori minori o uguali al valore soglia; LIQUIDITA' A BREVE TERMINE: si accende
il segnale in caso di valori minori o uguali al valore soglia; CASH FLOW / ATTIVO: si accende il segnale in
caso di valori minori o uguali al valore soglia; (INDEBITAMENTO PREVIDENZIALE + TRIBUTARIO) / ATTIVO: si
accende il segnale in caso di valori maggiori o uguali al valore soglia». Il testo dell'estensore diceva che
il verso non era scritto: non era vero, ed e' stato aggiunto ai tre testi di soglia.

Secondo S1 il segnale richiede il superamento **congiunto** di tutte e cinque le soglie, e solo se il
patrimonio netto e' positivo, il capitale sociale e' sopra il limite legale e il DSCR non e' disponibile o non e'
ritenuto affidabile: «superare n-1 soglie su n indici non assume la
rilevanza richiesta dalla norma». Due dei cinque indici richiedono il conto economico e l'app non li calcola:
con i soli dati dell'app il segnale CNDCEC non puo' essere ricostruito.

Differenze fra gli indici CNDCEC (S1 § 3.2.3) e i KPI dell'app, e giudizio sul confronto:

- **Indebitamento previdenziale e tributario** (KPI `tax_social_debt_on_assets_ratio`): stessa formula
  (D.12 + D.13 entro e oltre l'esercizio successivo, su totale attivo art. 2424). Confronto difendibile.
- **Liquidita'** (KPI `current_ratio`): S1 usa attivo circolante (voce C) entro l'esercizio successivo +
  ratei e risconti attivi, su debiti entro l'esercizio successivo + ratei e risconti passivi. L'app aggiunge
  al numeratore i crediti immobilizzati entro 12 mesi e i crediti verso soci gia' richiamati; se sono
  compilati i campi «oltre» dei ratei e risconti, li toglie da numeratore e denominatore, mentre S1 li
  conta per intero. Se i campi «oltre» sono vuoti, il valore dell'app e' uguale o maggiore dell'indice CNDCEC: un valore
  dell'app sopra la soglia non prova che l'indice CNDCEC lo sia. Confronto mantenuto perche' la differenza e'
  dichiarata nel testo del KPI e nel riferimento («numeratore piu' ampio»).
- **Adeguatezza patrimoniale** (KPI `debt_to_equity_excl_tfr`, che ne e' l'inverso): S1 usa patrimonio netto
  al netto dei crediti verso soci per versamenti ancora dovuti e dei dividendi deliberati, su debiti (D) +
  ratei e risconti passivi (E). L'app non fa queste due deduzioni, quindi 1 / KPI e' uguale o maggiore
  dell'indice CNDCEC. Gli inversi delle soglie non sono stampati perche' non compaiono nella fonte. Confronto
  mantenuto con le due avvertenze nel testo; e' il piu' debole dei tre e puo' essere tolto mettendo
  `threshold` a null (il test dell'app che conta tre soglie andrebbe allora aggiornato).

Nessuna soglia e' stata tolta.


## KPI

### 1. `current_ratio` — Indice di Liquidità Corrente

**Testo**: Un valore più alto indica che l'attivo a breve copre con più margine le passività a breve; un valore più basso indica un margine minore. Non dice se rimanenze e crediti siano davvero realizzabili né quando scadono i debiti nei dodici mesi. Fondi e TFR sono considerati interamente oltre 12 mesi e i ratei e risconti sono correnti salvo compilazione del campo «oltre»: l'indice può risultare sovrastimato. Rispetto all'indice di liquidità CNDCEC 2019 il numeratore comprende anche crediti immobilizzati entro 12 mesi e crediti verso soci richiamati.

**Soglia con fonte** (prassi professionale; fonti S1, S4; specifica per settore: si'): Indice di liquidità CNDCEC 2019 (in %: 100% = 1,00), simile ma non identico (nell'app il numeratore è più ampio). Segnale se minore o uguale alla soglia, solo con gli altri quattro indici: agricoltura 92,1%; estrazione, manifattura, prod. energia 93,7%; acqua, rifiuti, trasm. energia 84,2%; costruzione edifici 108,0%; ing. civile, costr. specializzate 101,1%; autoveicoli, ingrosso, distr. energia 101,4%; dettaglio, bar, ristoranti 89,8%; trasporto, magazzinaggio, hotel 86,0%; servizi alle imprese 95,4%; servizi alle persone 69,8%. Allerta mai entrata in vigore: sostituita dal D.Lgs. 83/2022.

**Dipende dal settore**: si'. Ragionamento, non dato: chi incassa subito e paga i fornitori a termine (dettaglio, ristorazione) opera con valori più bassi di chi tiene scorte e concede dilazioni (manifattura, ingrosso, costruzioni). La tabella CNDCEC 2019 riporta soglie diverse per settore.

**Fonti**: S1, S5, S2

**Tolto dal vecchio testo**: «1.2 - 2.0 (manifatturiero), 0.8 - 1.5 (servizi)» e «Un valore > 1 indica…»: intervalli senza fonte; «uso inefficiente degli asset»: giudizio non sostenibile dal solo indice.

**Verifica (2026-12-24)**: corretto: «un valore più basso indica che parte dei debiti a breve finanzia attivo fisso» (falso: vale solo sotto 1) → «un valore più basso indica un margine minore»; «debiti a breve» → «passività a breve» (il denominatore comprende ratei e risconti passivi); tolta la frase «Controllare anzianità dei crediti…» per fare posto alla differenza di formula con l'indice CNDCEC; soglia: aggiunti verso del segnale (minore o uguale), equivalenza 100% = 1,00 e «numeratore più ampio»; «allerta abrogata» → «mai entrata in vigore: sostituita»; nota di settore: «conferma» → «riporta». Numeri della soglia confermati cella per cella.

### 2. `quick_ratio` — Indice di Liquidità Immediata (Acid Test)

**Testo**: Un valore più alto indica che crediti a breve, attività finanziarie correnti e liquidità coprono le passività a breve senza contare sulle rimanenze; un valore più basso indica che il rimborso dipende di più dalla vendita del magazzino o da nuova finanza. Non dice nulla sull'effettiva esigibilità dei crediti né sugli affidamenti disponibili. Restano fuori rimanenze, ratei e risconti attivi e imposte anticipate; fondi e TFR sono considerati interamente oltre 12 mesi. Non esiste una soglia di legge: controllare lo scaduto clienti e confrontare con gli anni precedenti e con imprese simili.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: il peso delle rimanenze cambia molto tra settori (alto in commercio, manifattura e costruzioni, quasi nullo nei servizi), quindi la distanza dall'indice di liquidità corrente e il livello normale dell'indice non sono confrontabili tra settori.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «0.8 - 1.2. Soglia critica < 0.5 indica alto rischio» e «> 0.5-1.0 è generalmente considerato sano»: nessuna fonte; «soglia critica» suona come un test legale che non esiste.

**Verifica (2026-12-24)**: corretto: «coprono i debiti a breve» → «coprono le passività a breve» (il denominatore comprende ratei e risconti passivi); «titoli» → «attività finanziarie correnti» (tutto C.III, anche partecipazioni e derivati); «il rimborso dipende dalla vendita del magazzino» → «dipende di più…». Numeratore riletto in `positions.rs`: senza rimanenze, ratei e risconti attivi, imposte anticipate.

### 3. `cash_ratio` — Indice di Liquidità di Cassa (Cash Ratio)

**Testo**: Un valore più alto indica che una parte maggiore delle passività a breve è coperta dalle sole disponibilità liquide alla data di bilancio; un valore più basso indica maggiore dipendenza da incassi futuri e linee di credito. È la fotografia di un solo giorno, sensibile alle operazioni di fine esercizio, e non considera gli affidamenti non utilizzati né segnala eventuali vincoli sulla liquidità. Le disponibilità non sono compensate con i debiti verso banche. Non esiste una soglia di legge: leggere l'indice con il rendiconto finanziario e il budget di tesoreria.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: le imprese con incassi immediati o stagionali e le holding possono avere molta cassa a fine esercizio; quelle che lavorano su commessa o con fido bancario ne tengono poca senza che ciò indichi tensione.

**Fonti**: S2

**Tolto dal vecchio testo**: «0.2 - 0.5. Valori > 1 potrebbero indicare capitale inutilizzato» e «inefficiente gestione della cassa»: intervallo e giudizio senza fonte.

**Verifica (2026-12-24)**: corretto: «debiti a breve è pagabile» → «passività a breve è coperta»; «indica dipendenza» → «indica maggiore dipendenza»; «non considera… la liquidità vincolata» (si leggeva come se fosse esclusa dal numeratore) → «né segnala eventuali vincoli sulla liquidità»; S5 tolta dalle fonti (non definisce questo indice). Formula: C.IV / passività correnti.

### 4. `debt_to_equity` — Indice di Indebitamento Complessivo (Mezzi di terzi / Patrimonio netto)

**Testo**: Un valore più alto indica che l'impresa si finanzia di più con mezzi di terzi rispetto al capitale proprio; un valore più basso indica maggiore autonomia patrimoniale. Non distingue debito finanziario e commerciale né breve e lungo termine, e non compensa la liquidità. Il numeratore comprende anche fondi, TFR e ratei e risconti passivi. Con patrimonio netto negativo o nullo l'indice è «n.s.». Non esiste una soglia di legge: verificare composizione e scadenze delle passività e la capacità di servirle con i flussi di cassa.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: settori ad alta intensità di capitale e con flussi stabili (immobiliare, utility, infrastrutture) sostengono più debito di settori con ricavi volatili; nel commercio il debito verso fornitori alza l'indice senza essere debito finanziario. Contano anche dimensione e sostegno dei soci.

**Fonti**: S5, S2, S3

**Tolto dal vecchio testo**: «< 1.0 (conservativo), < 2.0 (accettabile)», «> 2 indica alto rischio finanziario», «< 1 indica struttura finanziaria solida»: nessuna fonte e formulazione da test legale.

**Verifica (2026-12-24)**: confermato (mezzi di terzi = passività correnti + consolidate, compresi fondi, TFR, ratei e risconti passivi; n.s. con PN ≤ 0).

### 5. `debt_ratio` — Indice di Indebitamento sul Totale Attivo (Debt Ratio)

**Testo**: Un valore più alto indica che una quota maggiore dell'attivo è finanziata da terzi; un valore più basso indica più capitale proprio. A stato patrimoniale quadrato è il complemento a uno del rapporto patrimonio netto / attivo, perciò supera 1 solo se il patrimonio netto è negativo (il valore è mostrato con un avviso). Non distingue natura e scadenza delle passività e risente dei criteri di valutazione dell'attivo. Non esiste una soglia di legge: leggerlo con gli indici di copertura e con l'andamento negli anni.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: stesse ragioni dell'indice di indebitamento complessivo; in più, attivi iscritti al costo storico e molto ammortizzati (imprese mature) fanno apparire l'indice più alto rispetto a imprese con attivi recenti o rivalutati.

**Fonti**: S2

**Tolto dal vecchio testo**: «< 0.5 (conservativo), < 0.7 (accettabile)», «> 0.7 indica alta leva finanziaria», «Investitori preferiscono valori bassi»: nessuna fonte.

**Verifica (2026-12-24)**: confermato il testo; S5 tolta dalle fonti (non definisce questo indice). Identita': mezzi di terzi / attivo = 1 − PN / attivo quando attivo = passivo, quindi > 1 ⇔ PN < 0; il codice mostra l'avviso con PN < 0.

### 6. `working_capital` — Capitale Circolante Netto (Working Capital)

**Testo**: Un importo positivo indica che l'attivo a breve supera le passività a breve; un importo negativo indica che passività a breve finanziano anche attivo fisso. È un importo in euro, non confrontabile tra imprese di dimensione diversa, e non coincide con il capitale circolante operativo perché comprende liquidità e debiti finanziari a breve. Fondi e TFR sono considerati interamente oltre 12 mesi, quindi può risultare sovrastimato. Un valore negativo non è di per sé un segnale di crisi: va letto con il ciclo incassi-pagamenti dell'attività.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: grande distribuzione, ristorazione e imprese che incassano anticipi operano spesso con circolante negativo in modo fisiologico; manifattura, ingrosso e costruzioni hanno bisogno di circolante positivo per finanziare scorte, lavori in corso e crediti.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «Positivo e stabile» e «Valore positivo indica liquidità sufficiente»: regola senza fonte e non vera per i settori a circolante negativo fisiologico.

**Verifica (2026-12-24)**: corretto: «debiti a breve» → «passività a breve» (due volte: la formula sottrae anche ratei e risconti passivi). Identita': AC − PC = PN + PCons − AF quando attivo = passivo, quindi CCN < 0 ⇔ passività a breve finanziano attivo fisso.

### 7. `asset_rigidity_index` — Indice di Rigidità degli Attivi

**Testo**: Un valore più alto indica un attivo più immobilizzato (attivo fisso: immobilizzazioni, senza i crediti immobilizzati entro 12 mesi, e crediti oltre 12 mesi), che torna liquido in tempi lunghi; un valore più basso indica una struttura più leggera. Non è di per sé un pregio o un difetto: descrive il modello di attività. Non dice se gli immobilizzi sono finanziati con fonti durevoli: per questo servono gli indici di copertura. Risente di ammortamenti, rivalutazioni e beni in leasing o in affitto, che di norma non sono nell'attivo. Non esistono soglie di legge.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: è l'indice che più dipende dal settore. Industria pesante, alberghi, utility, immobiliari e holding di partecipazioni hanno attivo molto immobilizzato; commercio, servizi professionali e società su commessa molto meno.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «0.3 - 0.6 dipende dal settore», «> 0.7 indica alta rigidità»: intervalli senza fonte.

**Verifica (2026-12-24)**: confermato (AF / totale attivo; AF comprende anche crediti verso soci non richiamati e la quota «oltre» dei ratei e risconti attivi, non citati nel testo). **2026-12-25**: precisato che l'attivo fisso esclude i crediti immobilizzati (B.III.2) entro 12 mesi: il testo di prima portava a un altro numero.

### 8. `asset_elasticity_index` — Indice di Elasticità degli Attivi

**Testo**: È il complemento a uno dell'indice di rigidità. Un valore più alto indica una quota maggiore di rimanenze, crediti a breve, attività finanziarie correnti e liquidità; un valore più basso indica una quota maggiore di attivo fisso. Non misura la qualità dell'attivo a breve: scorte lente o crediti di difficile incasso alzano l'indice senza migliorare la liquidità. I ratei e risconti attivi sono compresi, salvo la quota indicata nel campo «oltre». Non esistono soglie di legge: confrontare con la storia dell'impresa e con il settore.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: speculare alla rigidità. Commercio, servizi e lavori su commessa hanno attivo in prevalenza a breve; industria, alberghi, utility e holding in prevalenza immobilizzato.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «0.4 - 0.7 dipende dal settore», «> 0.8 indica possibile inefficienza», «< 0.3 indica alta rigidità»: intervalli e giudizi senza fonte.

**Verifica (2026-12-24)**: corretto: «un attivo fatto in prevalenza di…» / «prevalenza di immobilizzazioni» → «una quota maggiore di…» / «una quota maggiore di attivo fisso» (piu' alto non vuol dire prevalente). Identita': AC + AF = totale attivo per costruzione, quindi elasticita' = 1 − rigidita'.

### 9. `fixed_asset_coverage_ratio` — Indice di Copertura degli Immobilizzi

**Testo**: Un valore più alto indica che una parte maggiore dell'attivo fisso è finanziata con capitale proprio; un valore più basso, che pesano di più i mezzi di terzi. Da solo non segnala uno squilibrio: va letto con la copertura che include le passività oltre 12 mesi. L'attivo fisso non coincide con la classe B: esclude i crediti B.III.2 entro 12 mesi e comprende le altre voci oltre 12 mesi. Con patrimonio netto negativo il valore è mostrato con un avviso. Per il CNDCEC (2009) non esistono indicatori o valori generalmente accettati per accertare in modo assoluto se una società è sottocapitalizzata.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: le imprese con pochi immobilizzi (servizi, commercio) mostrano valori alti anche con poco patrimonio; quelle ad alta intensità di capitale finanziano normalmente parte degli immobilizzi con debito a lungo termine.

**Fonti**: S5, S2

**Tolto dal vecchio testo**: «> 0.5 (solido), > 1.0 (eccellente)», «< 0.5 indica rischio», «> 2.0 può indicare capitale inutilizzato»: nessuna fonte.

**Verifica (2026-12-24)**: corretto: «coperti in misura maggiore da debiti» → «da mezzi di terzi» (anche fondi e TFR); «non esistono valori generalmente accettati per dire se una società è sottocapitalizzata: contano settore e dimensione» → «non esistono indicatori o valori generalmente accettati per accertare in modo assoluto se una società è sottocapitalizzata» (aderente alla citazione S5, che elenca cinque fattori e non due). **2026-12-25**: precisato che l'attivo fisso esclude i crediti immobilizzati (B.III.2) entro 12 mesi: il testo di prima portava a un altro numero.

### 10. `tax_social_debt_on_assets_ratio` — Indice Debiti Tributari/Previdenziali su Attivo

**Testo**: Un valore più alto indica che i debiti verso erario ed enti previdenziali pesano di più sull'attivo; un valore più basso indica un peso minore. Non misura lo scaduto: comprende anche debiti non ancora scaduti (IVA e ritenute dell'ultimo periodo, rateizzazioni regolari) e dipende dalla data di chiusura. Sono sommate le quote entro e oltre 12 mesi; se i campi non sono compilati il risultato è «n.d.». Un aumento va spiegato: controllare versamenti F24, rateizzazioni in corso e debiti scaduti.

**Soglia con fonte** (prassi professionale; fonti S1, S4; specifica per settore: si'): Indice CNDCEC 2019 con la stessa formula, in % dell'attivo (5,6% = 0,056). Segnale se maggiore o uguale alla soglia, solo insieme agli altri quattro indici: agricoltura 5,6%; estrazione, manifattura, prod. energia 4,9%; acqua, rifiuti, trasm. energia 6,5%; costruzione edifici 3,8%; ing. civile, costr. specializzate 5,3%; autoveicoli, ingrosso, distr. energia 2,9%; dettaglio, bar, ristoranti 7,8%; trasporto, magazzinaggio, hotel 10,2%; servizi alle imprese 11,9%; servizi alle persone 14,6%. Allerta mai entrata in vigore: sostituita dal D.Lgs. 83/2022.

**Dipende dal settore**: si'. Dato della fonte: la tabella CNDCEC 2019 riporta valori diversi per ciascuno dei dieci raggruppamenti di settore. Ragionamento: le imprese ad alta intensità di lavoro e con pochi attivi (servizi) hanno fisiologicamente più debiti previdenziali e per ritenute rispetto all'attivo.

**Fonti**: S1, S4, S3

**Tolto dal vecchio testo**: «Valori in crescita o molto alti richiedono attenzione. Utile per il risk assessment»: generico; sostituito dal riferimento alla tabella CNDCEC con il suo stato giuridico.

**Verifica (2026-12-24)**: corretto: «non ancora esigibili» → «non ancora scaduti» (coerente con «non misura lo scaduto»); soglia: aggiunti il verso del segnale (maggiore o uguale, S1 pag. 42) e l'equivalenza 5,6% = 0,056; «allerta abrogata» → «mai entrata in vigore: sostituita». Formula identica a quella CNDCEC (§ 3.2.3): confronto difendibile. Numeri confermati cella per cella.

### 11. `tangible_net_worth` — Patrimonio Netto Tangibile

**Testo**: Un importo più alto indica più patrimonio netto dopo aver sottratto le immobilizzazioni immateriali; un importo negativo indica che le immobilizzazioni immateriali iscritte (avviamento, costi capitalizzati, marchi) superano il patrimonio netto. Non è una stima del valore di realizzo: gli immateriali possono avere valore e le altre attività possono valere meno del valore di bilancio. È un importo in euro, non confrontabile tra imprese di dimensione diversa. Verificare natura, recuperabilità e ammortamento degli immateriali.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: imprese cresciute per acquisizioni o basate su marchi, software e sviluppo hanno immateriali elevati e quindi un patrimonio tangibile basso o negativo senza che ciò indichi di per sé debolezza; per imprese commerciali o industriali tradizionali lo stesso dato è meno usuale.

**Fonti**: S2

**Tolto dal vecchio testo**: «Positivo e stabile» e «Critico per valutazioni M&A»: regola senza fonte e affermazione fuori dallo scopo dell'analisi.

**Verifica (2026-12-24)**: corretto: «un importo negativo indica che il patrimonio netto è rappresentato per intero da immateriali» → «le immobilizzazioni immateriali iscritte superano il patrimonio netto» (PN − immateriali < 0 ⇔ immateriali > PN; vale anche con PN gia' negativo); «un patrimonio netto che regge anche senza contare…» → «più patrimonio netto dopo aver sottratto…» (descrive la formula, senza giudizio).

### 12. `equity_multiplier` — Moltiplicatore del Capitale Proprio (Leva finanziaria, Totale attivo / PN)

**Testo**: Un valore più alto indica che ogni euro di patrimonio netto sostiene più attivo, cioè più mezzi di terzi; il valore è 1 quando non ci sono passività. Contiene la stessa informazione dell'indice di indebitamento complessivo: a stato patrimoniale quadrato è pari a quell'indice più uno. Non distingue natura e scadenza delle passività. Con patrimonio netto negativo o nullo l'indice è «n.s.». Non esiste una soglia di legge: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: stesse ragioni dell'indice di indebitamento complessivo. Attività con flussi stabili e attivi finanziabili sostengono una leva più alta di attività con ricavi volatili.

**Fonti**: S2

**Tolto dal vecchio testo**: «1.5 - 3.0 (accettabile)», «> 4 indica alta leva finanziaria e rischio»: nessuna fonte.

**Verifica (2026-12-24)**: confermato il testo; S5 tolta dalle fonti (non definisce questo indice). Identita': attivo / PN = 1 + mezzi di terzi / PN quando attivo = passivo.

### 13. `long_term_debt_to_equity` — Debiti Finanziari oltre 12 mesi su Patrimonio Netto

**Testo**: Un valore più alto indica più debito finanziario a medio-lungo termine per ogni euro di patrimonio netto; un valore più basso indica minore ricorso a finanziamenti durevoli. Non comprende i debiti finanziari entro 12 mesi (scoperti, rate in scadenza): un valore basso non significa poco debito bancario. Sono esclusi acconti, fornitori, debiti tributari, previdenziali e altri debiti oltre 12 mesi, fondi e TFR; sono compresi finanziamenti dei soci e debiti verso imprese del gruppo oltre 12 mesi. Nessuna compensazione con la liquidità. Con patrimonio netto negativo o nullo: «n.s.».

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: il debito a lungo termine segue gli investimenti. È normale che sia più alto in immobiliare, industria ad alta intensità di capitale, energia e alberghi, e quasi assente in servizi e commercio, che usano soprattutto credito a breve.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «< 1.0 (conservativo), < 2.0 (accettabile)», «> 2 indica alta dipendenza da debiti a lungo termine»: nessuna fonte.

**Verifica (2026-12-24)**: corretto: «Sono esclusi acconti e fornitori oltre 12 mesi, fondi e TFR» → aggiunti «debiti tributari, previdenziali e altri debiti» (D.12–D.14 oltre 12 mesi non sono nel numeratore). Numeratore riletto in `positions.rs`: D.1–D.5, D.8 e debiti verso imprese del gruppo oltre 12 mesi.

### 14. `intangible_assets_ratio` — Incidenza delle Attività Immateriali

**Testo**: Un valore più alto indica che una quota maggiore dell'attivo è fatta di immobilizzazioni immateriali (costi di sviluppo, brevetti, marchi, avviamento); un valore più basso indica un peso minore di queste voci. Non misura il valore degli intangibili dell'impresa: quelli generati internamente spesso non sono iscritti in bilancio. Un aumento può derivare da acquisizioni, capitalizzazione di costi o rivalutazioni: verificare in nota integrativa recuperabilità e piani di ammortamento. Non esistono soglie di legge.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: valori alti sono usuali in software, farmaceutica, marchi e in imprese cresciute per acquisizioni (avviamento); bassi in industria tradizionale, costruzioni e commercio.

**Fonti**: S2

**Tolto dal vecchio testo**: «< 0.2 (manifatturiero), < 0.5 (servizi/tech)», «> 0.5 indica forte dipendenza… Rischioso se overvalued»: intervalli senza fonte.

**Verifica (2026-12-24)**: corretto: «un attivo più materiale o finanziario» → «un peso minore di queste voci» (il resto dell'attivo comprende anche l'attivo corrente). Formula: B.I / totale attivo.

### 15. `financial_assets_ratio` — Incidenza delle Attività Finanziarie

**Testo**: Un valore più alto indica che una quota maggiore dell'attivo è costituita da immobilizzazioni finanziarie (partecipazioni, crediti, titoli) e da attività finanziarie non immobilizzate; un valore più basso indica un peso minore di queste voci. Non dice nulla su rendimento, liquidabilità e rischio di questi investimenti, né sul loro valore corrente. Le disponibilità liquide non sono comprese. Con valori elevati gli altri indici descrivono poco l'attività: verificare i rapporti con controllate e collegate e, se esiste, il bilancio consolidato.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: dipende dal modello di attività più che dal settore merceologico. Nelle holding e nelle capogruppo le partecipazioni sono la parte principale dell'attivo; nelle imprese operative senza partecipazioni l'indice è vicino a zero.

**Fonti**: S2

**Tolto dal vecchio testo**: Nessun numero nel vecchio testo; riscritta la frase «può indicare una strategia di investimento» per dire che cosa controllare.

**Verifica (2026-12-24)**: corretto: «partecipazioni, crediti finanziari e titoli, immobilizzati e non» → «immobilizzazioni finanziarie (partecipazioni, crediti, titoli) e attività finanziarie non immobilizzate» (i crediti contano solo se immobilizzati); «un attivo in prevalenza operativo» → «un peso minore di queste voci» (il resto puo' essere liquidita'). Numeratore riletto in `positions.rs`: B.III intero + C.III.

### 16. `non_current_assets_coverage` — Copertura Attività Non Correnti

**Testo**: Un valore più alto indica che l'attivo fisso è coperto con più margine da fonti durevoli (patrimonio netto e passività oltre 12 mesi). A stato patrimoniale quadrato, un valore inferiore a 1 equivale a un capitale circolante netto negativo: passività a breve finanziano attivo fisso. È un'identità contabile, non una soglia di legge: quanto pesi dipende dal ciclo incassi-pagamenti dell'attività. Fondi e TFR sono considerati interamente oltre 12 mesi, perciò la copertura può risultare sovrastimata. Verificare le scadenze effettive dei finanziamenti.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: le imprese che incassano prima di pagare (dettaglio, ristorazione) reggono una copertura più bassa; quelle con ciclo lungo (costruzioni, impianti su commessa) hanno bisogno di più fonti durevoli.

**Fonti**: S5, S2

**Tolto dal vecchio testo**: «> 1.0 (solido), < 1.0 indica rischio», «Critico per bancabilità»: regola senza fonte; resta solo l'identità con il capitale circolante netto, dichiarata come tale.

**Verifica (2026-12-24)**: corretto: «Per costruzione» → «A stato patrimoniale quadrato»; «debiti a breve» → «passività a breve». Prova: AC + AF = PN + PC + PCons ⇒ PN + PCons − AF = AC − PC; con AF > 0, (PN + PCons) / AF < 1 ⇔ AC − PC < 0. Senza quadratura l'identita' non vale.

### 17. `net_working_capital_ratio` — Incidenza del Capitale Circolante Netto

**Testo**: Rapporta il capitale circolante netto al totale attivo, per confrontarlo negli anni e tra imprese di dimensione diversa. Un valore più alto indica più attivo a breve finanziato con fonti durevoli; un valore negativo indica che passività a breve finanziano attivo fisso. Non distingue un circolante alto per scorte lente o crediti incagliati da uno alto per liquidità. Fondi e TFR sono considerati interamente oltre 12 mesi. Non esistono soglie di legge: il livello normale dipende dal ciclo operativo.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: come per il capitale circolante netto. Negativo in modo fisiologico dove si incassa subito e si paga a termine; positivo e ampio dove scorte, lavori in corso e crediti sono rilevanti.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «0.1 - 0.3 (ottimale)», «> 0.4 indica possibile inefficienza»: intervalli senza fonte.

**Verifica (2026-12-24)**: corretto: «debiti a breve finanziano attivo fisso» → «passività a breve…». Formula: CCN / totale attivo; CCN = PN + PCons − AF a stato patrimoniale quadrato.

### 18. `debt_to_equity_excl_tfr` — Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Patrimonio Netto

**Testo**: Un valore più alto indica più debiti e ratei e risconti passivi per ogni euro di patrimonio netto; un valore più basso indica maggiore capitalizzazione. Fondi per rischi e oneri e TFR sono esclusi, quindi l'indice non supera l'indebitamento complessivo. Comprende anche debiti commerciali e risconti passivi, non solo debito finanziario. È l'inverso dell'indice di adeguatezza patrimoniale CNDCEC 2019, che però detrae dal patrimonio netto i crediti verso soci per versamenti ancora dovuti e i dividendi deliberati. Con patrimonio netto negativo o nullo: «n.s.».

**Soglia con fonte** (prassi professionale; fonti S1, S4; specifica per settore: si'): Indice inverso CNDCEC 2019 (patrimonio netto rettificato / debiti totali): simile a 1 diviso questo indice (non rettificato). Segnale se minore o uguale alla soglia, solo con gli altri quattro indici: agricoltura 9,4%; estrazione, manifattura, prod. energia 7,6%; acqua, rifiuti, trasm. energia 6,7%; costruzione edifici 4,9%; ing. civile, costr. specializzate 5,3%; autoveicoli, ingrosso, distr. energia 6,3%; dettaglio, bar, ristoranti 4,2%; trasporto, magazzinaggio, hotel 4,1%; servizi alle imprese 5,2%; servizi alle persone 2,3%. Allerta mai entrata in vigore: sostituita dal D.Lgs. 83/2022.

**Dipende dal settore**: si'. Dato della fonte: la tabella CNDCEC 2019 riporta, per l'indice inverso, valori diversi per ciascun raggruppamento di settore. Ragionamento: valgono le ragioni dell'indice di indebitamento complessivo.

**Fonti**: S1, S4, S5

**Tolto dal vecchio testo**: «< 1.0 (conservativo), < 2.0 (accettabile)», «> 2 indica alto rischio finanziario»: nessuna fonte; «quadro più realistico della leva» non dimostrabile.

**Verifica (2026-12-24)**: corretto: «È l'inverso dell'indice di adeguatezza patrimoniale del documento CNDCEC 2019» → «…che però detrae dal patrimonio netto i crediti verso soci per versamenti ancora dovuti e i dividendi deliberati» (S1 § 3.2.3); «è più basso dell'indebitamento complessivo» → «non supera…» (senza fondi e TFR coincidono); soglia: aggiunti «rettificato», il verso (minore o uguale) e il rapporto con 1 diviso questo indice, che non ha la rettifica; «allerta abrogata» → «mai entrata in vigore: sostituita». Numeri confermati cella per cella. Confronto mantenuto perche' la differenza e' dichiarata; resta il piu' debole dei tre (indice inverso e patrimonio netto non rettificato).

### 19. `debt_ratio_excl_tfr` — Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Totale Attivo

**Testo**: Un valore più alto indica che una quota maggiore dell'attivo è finanziata da debiti e ratei e risconti passivi; un valore più basso indica più capitale proprio, fondi e TFR. Poiché fondi e TFR sono esclusi, non supera l'indice di indebitamento sul totale attivo: la differenza è il peso di fondi e TFR. Non distingue debiti finanziari, commerciali, tributari e risconti passivi (per esempio contributi rinviati a esercizi futuri). Non esiste una soglia di legge: leggerlo con la composizione dei debiti per natura e scadenza.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: stesse ragioni dell'indice di indebitamento sul totale attivo; in più il peso del TFR cambia con l'intensità di lavoro e con la scelta di destinazione del TFR, quindi la distanza dall'indice complessivo varia tra imprese.

**Fonti**: S2

**Tolto dal vecchio testo**: «< 0.5 (conservativo), < 0.7 (accettabile)», «> 0.7 indica alta leva finanziaria», «evita sovrastima dell'indebitamento»: nessuna fonte.

**Verifica (2026-12-24)**: corretto: «è inferiore all'indice…» → «non supera l'indice…» (senza fondi e TFR i due valori coincidono); S5 tolta dalle fonti (non definisce questo indice). Identita': indice complessivo − questo indice = (fondi + TFR) / attivo.

## Non verificato

- Approvazione ministeriale degli indici CNDCEC: nessun decreto trovato e una fonte secondaria (agosto 2021)
  dice che non c'e' mai stata; manca una fonte primaria: `da verificare`.
- S5 resta una copia sul sito di un Ordine territoriale: l'indirizzo CNDCEC originale non risponde piu'.
- Le fonti in S6 non sono state aperte: nessuna soglia di manuale e nessuna statistica di settore e' riportata; le
  frasi dei KPI 7 (leasing) e 14 (intangibili generati internamente) non hanno una fonte aperta.
- Le note «Dipende dal settore» sono ragionamenti dell'estensore: il verificatore ne ha controllato la
  coerenza con le formule, non l'esattezza empirica (nessuna statistica di settore e' stata aperta).
- Alcune frasi indicano che cosa controllare («controllare lo scaduto clienti», «verificare le scadenze effettive
  dei finanziamenti»): sono indicazioni di lettura per il professionista, non consigli all'impresa; sono state
  lasciate.
