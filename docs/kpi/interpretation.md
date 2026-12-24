# Testi di interpretazione dei 19 KPI

Generato il 24/12/2026. Sostituisce i campi `rule_of_thumb_unsourced` e `interpretation_notes` di
`src/app_logic/kpi_config.rs`, che non hanno fonte. I testi pronti per l'app sono in
`docs/kpi/interpretation.json` (stesse chiavi di `kpi_config.rs`). Le formule sono quelle della sezione
«Implementazione nel codice e decisioni reversibili» di `docs/kpi/definitions.md`.

## Regole seguite

- Un numero compare solo se e' contenuto in una fonte aperta il 24/12/2026 e citata qui sotto.
- Nessuna soglia e' una regola di legge. Le sole soglie numeriche riportate sono quelle del documento
  CNDCEC 2019 (S1): prassi professionale, distinta per settore, nata per un sistema di allerta che il
  D.Lgs. 83/2022 ha tolto dal codice della crisi (S4). Valgono come riferimento storico.
- Le frasi su «1» nei KPI 5, 12 e 16 sono identita' aritmetiche della formula (attivo = passivo), non soglie.
- La dipendenza dal settore e' sempre un ragionamento dell'estensore, salvo dove e' indicato «dato della fonte».
- Perche' gli indicatori contano: art. 2428, co. 2, c.c. (S2) chiede nella relazione sulla gestione «gli
  indicatori di risultato finanziari»; art. 2086, co. 2, c.c. (S3) chiede assetti adeguati «anche in funzione
  della rilevazione tempestiva della crisi». Nessuna delle due norme fissa valori.

## Fonti

| Id | Riferimento | URL | Consultata | Stato | Natura | Citazione | Note |
|---|---|---|---|---|---|---|---|
| S1 | CNDCEC, «Crisi d'impresa. Gli indici dell'allerta», ex art. 13, co. 2, Codice della crisi e dell'insolvenza, 20 ottobre 2019, copia del sito CNDCEC, 50 pagine (il testo reca «Bozza del 19 ottobre 2019»; indici mai approvati con decreto ministeriale secondo fonte secondaria): § 3.1.3 pagg. 17-18, § 3.2.3 pag. 21, tabella «Soglie di allerta» e verso dei segnali pag. 42 | <https://commercialisti.it/documents/20182/1236821/codice+crisi_definizioni+indici+(ott+2019).pdf/2072f95c-22a2-41e1-bd2f-7e7c7153ed84> | 2026-12-24 | **aperta** | prassi professionale (superata: sistema di allerta non piu' nel codice, vedi S4) | «Questi 5 indici hanno significato se contemporaneamente utilizzati, fornendo ciascuno, ove isolatamente considerato, solo viste parziali di eventuali indizi di crisi.» | Tabella delle soglie: e' un'immagine, letta dalla pagina 12 renderizzata (pdftoppm). Formule lette nel testo del § 3.2.3. Il testo letto non dice in modo esplicito il verso del superamento di ciascuna soglia. Copia ospitata da un sito terzo, non dal sito CNDCEC. |
| S2 | Codice civile (R.D. 16 marzo 1942, n. 262), art. 2428 «Relazione sulla gestione», co. 2, testo vigente su Normattiva (articolo in vigore dal 1/1/2016) | <https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:regio.decreto:1942-03-16;262:2~art2428> | 2026-12-24 | **aperta** | normativa (nessuna soglia numerica) | «gli indicatori di risultato finanziari e, se del caso, quelli non finanziari pertinenti all'attività specifica della società» | Spiega perche' gli indicatori contano; non fissa valori. |
| S3 | Codice civile (R.D. 16 marzo 1942, n. 262), art. 2086 «Gestione dell'impresa», co. 2, testo vigente su Normattiva | <https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:regio.decreto:1942-03-16;262:2~art2086> | 2026-12-24 | **aperta** | normativa (nessuna soglia numerica) | «un assetto organizzativo, amministrativo e contabile adeguato alla natura e alle dimensioni dell'impresa, anche in funzione della rilevazione tempestiva della crisi dell'impresa e della perdita della continuità aziendale» | Spiega perche' gli indicatori contano; non fissa valori. |
| S4 | D.Lgs. 17 giugno 2022, n. 83, «Modifiche al codice della crisi d'impresa e dell'insolvenza di cui al decreto legislativo 12 gennaio 2019, n. 14», GU Serie Generale n. 152 del 01-07-2022 | <https://www.gazzettaufficiale.it/eli/id/2022/07/01/22G00090/sg> | 2026-12-24 | **aperta in parte** | normativa (nessuna soglia di bilancio) | «Entrata in vigore del provvedimento: 15/07/2022» | In questa sessione letti solo titolo, estremi e data di entrata in vigore sulla pagina GU. Che l'art. 6 abbia sostituito il Titolo II del CCII togliendo gli indici dell'art. 13 non e' stato riletto qui: e' ripreso da docs/kpi/definitions.md (fonte S1 di quel documento, letta da un altro agente). |
| S5 | CNDCEC, «La relazione sulla gestione dei bilanci d'esercizio alla luce delle novità introdotte dal D.Lgs. 32/2007», Roma, 14 gennaio 2009, 31 pagine: pagg. 18-20 (indicatori di solidita') e 24-25 (indicatori di solvibilita') | <https://www.odcec.roma.it/storage/media/attachments/170_Relazione%20Bilancio1.pdf> | 2026-12-24 | **aperta** | prassi professionale (definizioni; nessuna soglia numerica nelle pagine lette) | «non esistono indicatori o valori generalmente accettati che siano in grado di accertare in modo assoluto se la società risulta sottocapitalizzata; ciascun caso deve essere studiato separatamente in funzione di taluni fattori caratteristici, quali: il settore operativo, le dimensioni della società, la credibilità creditizia, le possibilità di intervento dei soci nonché la storia e l'esperienza della struttura aziendale» | La citazione sta a cavallo delle pagg. 18-19. Definisce quoziente di disponibilita', quoziente di tesoreria, quozienti primario e secondario di struttura, quoziente di indebitamento complessivo. Copia ospitata dal sito di un Ordine territoriale. Lette solo le pagine indicate. |
| S6 | Non aperte in questa sessione: art. 3 CCII (D.Lgs. 14/2019) su Normattiva; principi contabili OIC; statistiche settoriali Banca d'Italia, Cerved, ISTAT; glossario Borsa Italiana; manuali e dispense universitarie di analisi di bilancio | - | 2026-12-24 | **non aperta** | - | - | Nessun numero e nessuna affermazione dei testi dipende da queste fonti. Le soglie di manuale (per esempio i valori «di equilibrio» dei quozienti di liquidita' e di struttura) non sono riportate perche' nessuna fonte che le contenga e' stata aperta. |

### Tabella «Soglie di allerta» del documento CNDCEC 2019 (S1, pag. 12)

Valori in percentuale, letti dalla pagina renderizzata (la tabella e' un'immagine). Sono riportate le tre
colonne che riguardano KPI dell'app; le altre due (oneri finanziari / ricavi, cash flow / attivo) richiedono
il conto economico. Secondo S1 il segnale richiede il superamento **congiunto** di tutte e cinque le soglie,
e solo se il patrimonio netto e' positivo e il DSCR non e' disponibile: «superare n-1 soglie su n indici non
assume la rilevanza richiesta dalla norma». Il verso del superamento (indice sotto o sopra la soglia) non e'
scritto in modo esplicito nel testo letto: per logica economica e' «sotto» per le prime due colonne e
«sopra» per la terza (ragionamento, non citazione).

| Settore | Patrimonio netto / debiti totali % | Liquidita' a breve (attivita' a breve / passivita' a breve) % | (Indebitamento previdenziale + tributario) / attivo % |
|---|---:|---:|---:|
| (A) Agricoltura, silvicoltura e pesca | 9,4 | 92,1 | 5,6 |
| (B) Estrazione, (C) Manifattura, (D) Produzione energia/gas | 7,6 | 93,7 | 4,9 |
| (E) Fornitura acqua, reti fognarie, rifiuti, (D) Trasmissione energia/gas | 6,7 | 84,2 | 6,5 |
| (F41) Costruzione di edifici | 4,9 | 108,0 | 3,8 |
| (F42) Ingegneria civile, (F43) Costruzioni specializzate | 5,3 | 101,1 | 5,3 |
| (G45) Commercio ingrosso e dettaglio autoveicoli, (G46) Commercio ingrosso, (D) Distribuzione energia/gas | 6,3 | 101,4 | 2,9 |
| (G47) Commercio dettaglio, (I56) Bar e ristoranti | 4,2 | 89,8 | 7,8 |
| (H) Trasporto e magazzinaggio, (I55) Hotel | 4,1 | 86,0 | 10,2 |
| (JMN) Servizi alle imprese | 5,2 | 95,4 | 11,9 |
| (PQRS) Servizi alle persone | 2,3 | 69,8 | 14,6 |

Differenze fra gli indici CNDCEC (S1 § 3.2.3) e i KPI dell'app:

- **Liquidita'** (KPI `current_ratio`): S1 usa attivo circolante entro l'esercizio successivo + ratei e risconti
  attivi, su debiti entro l'esercizio successivo + ratei e risconti passivi. L'app aggiunge al numeratore i
  crediti immobilizzati entro 12 mesi e i crediti verso soci gia' richiamati. Indice simile, non identico.
- **Adeguatezza patrimoniale** (KPI `debt_to_equity_excl_tfr`, che ne e' l'inverso): S1 usa patrimonio netto
  al netto dei crediti verso soci per versamenti ancora dovuti e dei dividendi deliberati, su debiti (D) +
  ratei e risconti passivi (E). L'app non fa queste due deduzioni. Gli inversi delle soglie non sono
  stampati perche' non compaiono nella fonte.
- **Indebitamento previdenziale e tributario** (KPI `tax_social_debt_on_assets_ratio`): stessa formula
  (D.12 + D.13 entro e oltre l'esercizio successivo, su totale attivo).

## KPI

### 1. `current_ratio` — Indice di Liquidità Corrente

**Testo**: Un valore più alto indica che l'attivo a breve copre con più margine le passività a breve; un valore più basso indica un margine minore. Non dice se rimanenze e crediti siano davvero realizzabili né quando scadono i debiti nei dodici mesi. Fondi e TFR sono considerati interamente oltre 12 mesi e i ratei e risconti sono correnti salvo compilazione del campo «oltre»: l'indice può risultare sovrastimato. Rispetto all'indice di liquidità CNDCEC 2019 il numeratore comprende anche crediti immobilizzati entro 12 mesi e crediti verso soci richiamati.

**Soglia con fonte** (prassi professionale; fonti S1, S4; specifica per settore: si'): Indice di liquidità CNDCEC 2019 (in %: 100% = 1,00), simile ma non identico (nell'app il numeratore è più ampio). Segnale se minore o uguale alla soglia, solo con gli altri quattro indici: agricoltura 92,1%; estrazione, manifattura, prod. energia 93,7%; acqua, rifiuti, trasm. energia 84,2%; costruzione edifici 108,0%; ing. civile, costr. specializzate 101,1%; autoveicoli, ingrosso, distr. energia 101,4%; dettaglio, bar, ristoranti 89,8%; trasporto, magazzinaggio, hotel 86,0%; servizi alle imprese 95,4%; servizi alle persone 69,8%. Allerta mai entrata in vigore: sostituita dal D.Lgs. 83/2022.

**Dipende dal settore**: si'. Ragionamento, non dato: chi incassa subito e paga i fornitori a termine (dettaglio, ristorazione) opera con valori più bassi di chi tiene scorte e concede dilazioni (manifattura, ingrosso, costruzioni). La tabella CNDCEC 2019 riporta soglie diverse per settore.

**Fonti**: S1, S5, S2

**Tolto dal vecchio testo**: «1.2 - 2.0 (manifatturiero), 0.8 - 1.5 (servizi)» e «Un valore > 1 indica…»: intervalli senza fonte; «uso inefficiente degli asset»: giudizio non sostenibile dal solo indice.

### 2. `quick_ratio` — Indice di Liquidità Immediata (Acid Test)

**Testo**: Un valore più alto indica che crediti a breve, titoli e liquidità coprono i debiti a breve senza contare sulle rimanenze; un valore più basso indica che il rimborso dipende di più dalla vendita del magazzino o da nuova finanza. Non dice nulla sull'effettiva esigibilità dei crediti né sugli affidamenti disponibili. Restano fuori rimanenze, ratei e risconti attivi e imposte anticipate; fondi e TFR sono considerati interamente oltre 12 mesi. Non esiste una soglia di legge: controllare lo scaduto clienti e confrontare con gli anni precedenti e con imprese simili.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: il peso delle rimanenze cambia molto tra settori (alto in commercio, manifattura e costruzioni, quasi nullo nei servizi), quindi la distanza dall'indice di liquidità corrente e il livello normale dell'indice non sono confrontabili tra settori.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «0.8 - 1.2. Soglia critica < 0.5 indica alto rischio» e «> 0.5-1.0 è generalmente considerato sano»: nessuna fonte; «soglia critica» suona come un test legale che non esiste.

### 3. `cash_ratio` — Indice di Liquidità di Cassa (Cash Ratio)

**Testo**: Un valore più alto indica che una parte maggiore dei debiti a breve è pagabile con le sole disponibilità liquide alla data di bilancio; un valore più basso indica dipendenza da incassi futuri e linee di credito. È la fotografia di un solo giorno, sensibile alle operazioni di fine esercizio, e non considera gli affidamenti non utilizzati né la liquidità vincolata. Le disponibilità non sono compensate con i debiti verso banche. Non esiste una soglia di legge: leggere l'indice con il rendiconto finanziario e il budget di tesoreria.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: le imprese con incassi immediati o stagionali e le holding possono avere molta cassa a fine esercizio; quelle che lavorano su commessa o con fido bancario ne tengono poca senza che ciò indichi tensione.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «0.2 - 0.5. Valori > 1 potrebbero indicare capitale inutilizzato» e «inefficiente gestione della cassa»: intervallo e giudizio senza fonte.

### 4. `debt_to_equity` — Indice di Indebitamento Complessivo (Mezzi di terzi / Patrimonio netto)

**Testo**: Un valore più alto indica che l'impresa si finanzia di più con mezzi di terzi rispetto al capitale proprio; un valore più basso indica maggiore autonomia patrimoniale. Non distingue debito finanziario e commerciale né breve e lungo termine, e non compensa la liquidità. Il numeratore comprende anche fondi, TFR e ratei e risconti passivi. Con patrimonio netto negativo o nullo l'indice è «n.s.». Non esiste una soglia di legge: verificare composizione e scadenze delle passività e la capacità di servirle con i flussi di cassa.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: settori ad alta intensità di capitale e con flussi stabili (immobiliare, utility, infrastrutture) sostengono più debito di settori con ricavi volatili; nel commercio il debito verso fornitori alza l'indice senza essere debito finanziario. Contano anche dimensione e sostegno dei soci.

**Fonti**: S5, S2, S3

**Tolto dal vecchio testo**: «< 1.0 (conservativo), < 2.0 (accettabile)», «> 2 indica alto rischio finanziario», «< 1 indica struttura finanziaria solida»: nessuna fonte e formulazione da test legale.

### 5. `debt_ratio` — Indice di Indebitamento sul Totale Attivo (Debt Ratio)

**Testo**: Un valore più alto indica che una quota maggiore dell'attivo è finanziata da terzi; un valore più basso indica più capitale proprio. A stato patrimoniale quadrato è il complemento a uno del rapporto patrimonio netto / attivo, perciò supera 1 solo se il patrimonio netto è negativo (il valore è mostrato con un avviso). Non distingue natura e scadenza delle passività e risente dei criteri di valutazione dell'attivo. Non esiste una soglia di legge: leggerlo con gli indici di copertura e con l'andamento negli anni.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: stesse ragioni dell'indice di indebitamento complessivo; in più, attivi iscritti al costo storico e molto ammortizzati (imprese mature) fanno apparire l'indice più alto rispetto a imprese con attivi recenti o rivalutati.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «< 0.5 (conservativo), < 0.7 (accettabile)», «> 0.7 indica alta leva finanziaria», «Investitori preferiscono valori bassi»: nessuna fonte.

### 6. `working_capital` — Capitale Circolante Netto (Working Capital)

**Testo**: Un importo positivo indica che l'attivo a breve supera i debiti a breve; un importo negativo indica che debiti a breve finanziano anche attivo fisso. È un importo in euro, non confrontabile tra imprese di dimensione diversa, e non coincide con il capitale circolante operativo perché comprende liquidità e debiti finanziari a breve. Fondi e TFR sono considerati interamente oltre 12 mesi, quindi può risultare sovrastimato. Un valore negativo non è di per sé un segnale di crisi: va letto con il ciclo incassi-pagamenti dell'attività.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: grande distribuzione, ristorazione e imprese che incassano anticipi operano spesso con circolante negativo in modo fisiologico; manifattura, ingrosso e costruzioni hanno bisogno di circolante positivo per finanziare scorte, lavori in corso e crediti.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «Positivo e stabile» e «Valore positivo indica liquidità sufficiente»: regola senza fonte e non vera per i settori a circolante negativo fisiologico.

### 7. `asset_rigidity_index` — Indice di Rigidità degli Attivi

**Testo**: Un valore più alto indica un attivo più immobilizzato (immobilizzazioni e crediti oltre 12 mesi), che torna liquido in tempi lunghi; un valore più basso indica una struttura più leggera. Non è di per sé un pregio o un difetto: descrive il modello di attività. Non dice se gli immobilizzi sono finanziati con fonti durevoli: per questo servono gli indici di copertura. Risente di ammortamenti, rivalutazioni e beni in leasing o in affitto, che di norma non sono nell'attivo. Non esistono soglie di legge.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: è l'indice che più dipende dal settore. Industria pesante, alberghi, utility, immobiliari e holding di partecipazioni hanno attivo molto immobilizzato; commercio, servizi professionali e società su commessa molto meno.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «0.3 - 0.6 dipende dal settore», «> 0.7 indica alta rigidità»: intervalli senza fonte.

### 8. `asset_elasticity_index` — Indice di Elasticità degli Attivi

**Testo**: È il complemento a uno dell'indice di rigidità. Un valore più alto indica un attivo fatto in prevalenza di rimanenze, crediti a breve e liquidità; un valore più basso indica prevalenza di immobilizzazioni. Non misura la qualità dell'attivo a breve: scorte lente o crediti di difficile incasso alzano l'indice senza migliorare la liquidità. I ratei e risconti attivi sono compresi, salvo la quota indicata nel campo «oltre». Non esistono soglie di legge: confrontare con la storia dell'impresa e con il settore.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: speculare alla rigidità. Commercio, servizi e lavori su commessa hanno attivo in prevalenza a breve; industria, alberghi, utility e holding in prevalenza immobilizzato.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «0.4 - 0.7 dipende dal settore», «> 0.8 indica possibile inefficienza», «< 0.3 indica alta rigidità»: intervalli e giudizi senza fonte.

### 9. `fixed_asset_coverage_ratio` — Indice di Copertura degli Immobilizzi

**Testo**: Un valore più alto indica che una parte maggiore dell'attivo fisso è finanziata con capitale proprio; un valore più basso indica che gli immobilizzi sono coperti in misura maggiore da debiti. Da solo non segnala uno squilibrio: va letto con la copertura che comprende anche le passività oltre 12 mesi. Il denominatore è l'attivo fisso (immobilizzazioni nette più crediti oltre 12 mesi). Con patrimonio netto negativo il valore è mostrato con un avviso. Per il CNDCEC (2009) non esistono indicatori o valori generalmente accettati per accertare in modo assoluto se una società è sottocapitalizzata.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: le imprese con pochi immobilizzi (servizi, commercio) mostrano valori alti anche con poco patrimonio; quelle ad alta intensità di capitale finanziano normalmente parte degli immobilizzi con debito a lungo termine.

**Fonti**: S5, S2

**Tolto dal vecchio testo**: «> 0.5 (solido), > 1.0 (eccellente)», «< 0.5 indica rischio», «> 2.0 può indicare capitale inutilizzato»: nessuna fonte.

### 10. `tax_social_debt_on_assets_ratio` — Indice Debiti Tributari/Previdenziali su Attivo

**Testo**: Un valore più alto indica che i debiti verso erario ed enti previdenziali pesano di più sull'attivo; un valore più basso indica un peso minore. Non misura lo scaduto: comprende anche debiti non ancora esigibili (IVA e ritenute dell'ultimo periodo, rateizzazioni regolari) e dipende dalla data di chiusura. Sono sommate le quote entro e oltre 12 mesi; se i campi non sono compilati il risultato è «n.d.». Un aumento va spiegato: controllare versamenti F24, rateizzazioni in corso e debiti scaduti.

**Soglia con fonte** (prassi professionale; fonti S1, S4; specifica per settore: si'): Indice CNDCEC 2019 con la stessa formula, in % dell'attivo (5,6% = 0,056). Segnale se maggiore o uguale alla soglia, solo insieme agli altri quattro indici: agricoltura 5,6%; estrazione, manifattura, prod. energia 4,9%; acqua, rifiuti, trasm. energia 6,5%; costruzione edifici 3,8%; ing. civile, costr. specializzate 5,3%; autoveicoli, ingrosso, distr. energia 2,9%; dettaglio, bar, ristoranti 7,8%; trasporto, magazzinaggio, hotel 10,2%; servizi alle imprese 11,9%; servizi alle persone 14,6%. Allerta mai entrata in vigore: sostituita dal D.Lgs. 83/2022.

**Dipende dal settore**: si'. Dato della fonte: la tabella CNDCEC 2019 riporta valori diversi per ciascuno dei dieci raggruppamenti di settore. Ragionamento: le imprese ad alta intensità di lavoro e con pochi attivi (servizi) hanno fisiologicamente più debiti previdenziali e per ritenute rispetto all'attivo.

**Fonti**: S1, S4, S3

**Tolto dal vecchio testo**: «Valori in crescita o molto alti richiedono attenzione. Utile per il risk assessment»: generico; sostituito dal riferimento alla tabella CNDCEC con il suo stato giuridico.

### 11. `tangible_net_worth` — Patrimonio Netto Tangibile

**Testo**: Un importo più alto indica un patrimonio netto che regge anche senza contare le immobilizzazioni immateriali; un importo negativo indica che le immobilizzazioni immateriali iscritte (avviamento, costi capitalizzati, marchi) superano il patrimonio netto. Non è una stima del valore di realizzo: gli immateriali possono avere valore e le altre attività possono valere meno del valore di bilancio. È un importo in euro, non confrontabile tra imprese di dimensione diversa. Verificare natura, recuperabilità e ammortamento degli immateriali.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: imprese cresciute per acquisizioni o basate su marchi, software e sviluppo hanno immateriali elevati e quindi un patrimonio tangibile basso o negativo senza che ciò indichi di per sé debolezza; per imprese commerciali o industriali tradizionali lo stesso dato è meno usuale.

**Fonti**: S2

**Tolto dal vecchio testo**: «Positivo e stabile» e «Critico per valutazioni M&A»: regola senza fonte e affermazione fuori dallo scopo dell'analisi.

### 12. `equity_multiplier` — Moltiplicatore del Capitale Proprio (Leva finanziaria, Totale attivo / PN)

**Testo**: Un valore più alto indica che ogni euro di patrimonio netto sostiene più attivo, cioè più mezzi di terzi; il valore è 1 quando non ci sono passività. Contiene la stessa informazione dell'indice di indebitamento complessivo: a stato patrimoniale quadrato è pari a quell'indice più uno. Non distingue natura e scadenza delle passività. Con patrimonio netto negativo o nullo l'indice è «n.s.». Non esiste una soglia di legge: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: stesse ragioni dell'indice di indebitamento complessivo. Attività con flussi stabili e attivi finanziabili sostengono una leva più alta di attività con ricavi volatili.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «1.5 - 3.0 (accettabile)», «> 4 indica alta leva finanziaria e rischio»: nessuna fonte.

### 13. `long_term_debt_to_equity` — Debiti Finanziari oltre 12 mesi su Patrimonio Netto

**Testo**: Un valore più alto indica più debito finanziario a medio-lungo termine per ogni euro di patrimonio netto; un valore più basso indica minore ricorso a finanziamenti durevoli. Non comprende i debiti finanziari entro 12 mesi (scoperti, rate in scadenza): un valore basso non significa poco debito bancario. Sono esclusi acconti e fornitori oltre 12 mesi, fondi e TFR; sono compresi finanziamenti dei soci e debiti verso imprese del gruppo oltre 12 mesi. Nessuna compensazione con la liquidità. Con patrimonio netto negativo o nullo: «n.s.».

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: il debito a lungo termine segue gli investimenti. È normale che sia più alto in immobiliare, industria ad alta intensità di capitale, energia e alberghi, e quasi assente in servizi e commercio, che usano soprattutto credito a breve.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «< 1.0 (conservativo), < 2.0 (accettabile)», «> 2 indica alta dipendenza da debiti a lungo termine»: nessuna fonte.

### 14. `intangible_assets_ratio` — Incidenza delle Attività Immateriali

**Testo**: Un valore più alto indica che una quota maggiore dell'attivo è fatta di immobilizzazioni immateriali (costi di sviluppo, brevetti, marchi, avviamento); un valore più basso indica un attivo più materiale o finanziario. Non misura il valore degli intangibili dell'impresa: quelli generati internamente spesso non sono iscritti in bilancio. Un aumento può derivare da acquisizioni, capitalizzazione di costi o rivalutazioni: verificare in nota integrativa recuperabilità e piani di ammortamento. Non esistono soglie di legge.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: valori alti sono usuali in software, farmaceutica, marchi e in imprese cresciute per acquisizioni (avviamento); bassi in industria tradizionale, costruzioni e commercio.

**Fonti**: S2

**Tolto dal vecchio testo**: «< 0.2 (manifatturiero), < 0.5 (servizi/tech)», «> 0.5 indica forte dipendenza… Rischioso se overvalued»: intervalli senza fonte.

### 15. `financial_assets_ratio` — Incidenza delle Attività Finanziarie

**Testo**: Un valore più alto indica che una quota maggiore dell'attivo è investita in partecipazioni, crediti finanziari e titoli, immobilizzati e non; un valore più basso indica un attivo in prevalenza operativo. Non dice nulla su rendimento, liquidabilità e rischio di questi investimenti, né sul loro valore corrente. Le disponibilità liquide non sono comprese. Con valori elevati gli altri indici descrivono poco l'attività: verificare i rapporti con controllate e collegate e, se esiste, il bilancio consolidato.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: dipende dal modello di attività più che dal settore merceologico. Nelle holding e nelle capogruppo le partecipazioni sono la parte principale dell'attivo; nelle imprese operative senza partecipazioni l'indice è vicino a zero.

**Fonti**: S2

**Tolto dal vecchio testo**: Nessun numero nel vecchio testo; riscritta la frase «può indicare una strategia di investimento» per dire che cosa controllare.

### 16. `non_current_assets_coverage` — Copertura Attività Non Correnti

**Testo**: Un valore più alto indica che l'attivo fisso è coperto con più margine da fonti durevoli (patrimonio netto e passività oltre 12 mesi). A stato patrimoniale quadrato, un valore inferiore a 1 equivale a un capitale circolante netto negativo: debiti a breve finanziano attivo fisso. È un'identità contabile, non una soglia di legge: quanto pesi dipende dal ciclo incassi-pagamenti dell'attività. Fondi e TFR sono considerati interamente oltre 12 mesi, perciò la copertura può risultare sovrastimata. Verificare le scadenze effettive dei finanziamenti.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: le imprese che incassano prima di pagare (dettaglio, ristorazione) reggono una copertura più bassa; quelle con ciclo lungo (costruzioni, impianti su commessa) hanno bisogno di più fonti durevoli.

**Fonti**: S5, S2

**Tolto dal vecchio testo**: «> 1.0 (solido), < 1.0 indica rischio», «Critico per bancabilità»: regola senza fonte; resta solo l'identità con il capitale circolante netto, dichiarata come tale.

### 17. `net_working_capital_ratio` — Incidenza del Capitale Circolante Netto

**Testo**: Rapporta il capitale circolante netto al totale attivo, per confrontarlo negli anni e tra imprese di dimensione diversa. Un valore più alto indica più attivo a breve finanziato con fonti durevoli; un valore negativo indica che debiti a breve finanziano attivo fisso. Non distingue un circolante alto per scorte lente o crediti incagliati da uno alto per liquidità. Fondi e TFR sono considerati interamente oltre 12 mesi. Non esistono soglie di legge: il livello normale dipende dal ciclo operativo.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: come per il capitale circolante netto. Negativo in modo fisiologico dove si incassa subito e si paga a termine; positivo e ampio dove scorte, lavori in corso e crediti sono rilevanti.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «0.1 - 0.3 (ottimale)», «> 0.4 indica possibile inefficienza»: intervalli senza fonte.

### 18. `debt_to_equity_excl_tfr` — Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Patrimonio Netto

**Testo**: Un valore più alto indica più debiti e ratei e risconti passivi per ogni euro di patrimonio netto; un valore più basso indica maggiore capitalizzazione. Fondi per rischi e oneri e TFR sono esclusi, quindi l'indice è più basso dell'indebitamento complessivo. Comprende anche debiti commerciali e risconti passivi, non solo debito finanziario. È l'inverso dell'indice di adeguatezza patrimoniale CNDCEC 2019, che però detrae dal patrimonio netto i crediti verso soci per versamenti ancora dovuti e i dividendi deliberati. Con patrimonio netto negativo o nullo: «n.s.».

**Soglia con fonte** (prassi professionale; fonti S1, S4; specifica per settore: si'): CNDCEC 2019, indice inverso (patrimonio netto rettificato / debiti totali, in %): confrontarlo con 1 diviso questo indice. Segnale se minore o uguale alla soglia, solo insieme agli altri quattro indici: agricoltura 9,4%; estrazione, manifattura, prod. energia 7,6%; acqua, rifiuti, trasm. energia 6,7%; costruzione edifici 4,9%; ing. civile, costr. specializzate 5,3%; autoveicoli, ingrosso, distr. energia 6,3%; dettaglio, bar, ristoranti 4,2%; trasporto, magazzinaggio, hotel 4,1%; servizi alle imprese 5,2%; servizi alle persone 2,3%. Allerta mai entrata in vigore: sostituita dal D.Lgs. 83/2022.

**Dipende dal settore**: si'. Dato della fonte: la tabella CNDCEC 2019 riporta, per l'indice inverso, valori diversi per ciascun raggruppamento di settore. Ragionamento: valgono le ragioni dell'indice di indebitamento complessivo.

**Fonti**: S1, S4, S5

**Tolto dal vecchio testo**: «< 1.0 (conservativo), < 2.0 (accettabile)», «> 2 indica alto rischio finanziario»: nessuna fonte; «quadro più realistico della leva» non dimostrabile.

### 19. `debt_ratio_excl_tfr` — Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Totale Attivo

**Testo**: Un valore più alto indica che una quota maggiore dell'attivo è finanziata da debiti e ratei e risconti passivi; un valore più basso indica più capitale proprio, fondi e TFR. Poiché fondi e TFR sono esclusi, è inferiore all'indice di indebitamento sul totale attivo: la differenza è il peso di fondi e TFR. Non distingue debiti finanziari, commerciali, tributari e risconti passivi (per esempio contributi rinviati a esercizi futuri). Non esiste una soglia di legge: leggerlo con la composizione dei debiti per natura e scadenza.

**Soglia**: nessuna. Non c'e' una soglia di legge e nessuna fonte aperta contiene un valore di riferimento: confrontare con la storia dell'impresa e con imprese dello stesso settore e dimensione.

**Dipende dal settore**: si'. Ragionamento, non dato: stesse ragioni dell'indice di indebitamento sul totale attivo; in più il peso del TFR cambia con l'intensità di lavoro e con la scelta di destinazione del TFR, quindi la distanza dall'indice complessivo varia tra imprese.

**Fonti**: S2, S5

**Tolto dal vecchio testo**: «< 0.5 (conservativo), < 0.7 (accettabile)», «> 0.7 indica alta leva finanziaria», «evita sovrastima dell'indebitamento»: nessuna fonte.

## Non verificato

- S1 e S5 sono copie su siti terzi, non scaricate dal sito CNDCEC.
- Di S4 e' stata letta solo la pagina di frontespizio in Gazzetta Ufficiale; l'articolato no.
- Le fonti in S6 non sono state aperte: nessuna soglia di manuale e nessuna statistica di settore e' riportata.
- I testi non sono ancora collegati all'app e non sono stati visti da un revisore.
