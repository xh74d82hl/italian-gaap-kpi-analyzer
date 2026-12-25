# italian-gaap-kpi-analyzer — indici di bilancio dallo stato patrimoniale art. 2424 c.c.

English version: [README.en.md](./README.en.md)

**Sito del progetto:** <https://xh74d82hl.github.io/italian-gaap-kpi-analyzer/>

![Licenza](https://img.shields.io/github/license/xh74d82hl/italian-gaap-kpi-analyzer)
![Edizione Rust](https://img.shields.io/badge/rust-2021%20edition-orange)
![Axum](https://img.shields.io/badge/axum-0.7-blue)

Un'applicazione web locale, scritta in Rust (Axum + Askama), che calcola 19 indici patrimoniali e finanziari a partire dalle voci dello stato patrimoniale nello schema dell'art. 2424 del codice civile.

## Indice

- [Che cos'è e a chi serve](#che-cosè-e-a-chi-serve)
- [Limiti e problemi noti](#limiti-e-problemi-noti)
- [Che cosa calcola](#che-cosa-calcola)
- [Schermate](#schermate)
- [Installazione e avvio](#installazione-e-avvio)
- [Come si usa](#come-si-usa)
- [Riservatezza](#riservatezza)
- [Test](#test)
- [Documentazione](#documentazione)
- [Roadmap](#roadmap)
- [Contribuire](#contribuire)
- [Licenza](#licenza)

## Che cos'è e a chi serve

Si scelgono gli indici, si digitano le voci dello stato patrimoniale e si ottiene, per ogni indice, il valore, la formula applicata con le voci di bilancio che la compongono e gli eventuali avvisi. È pensata per chi legge bilanci italiani redatti in forma ordinaria: commercialisti, revisori, analisti, studenti, imprenditori.

È uno strumento di calcolo, non un giudizio sull'impresa: non assegna voti e non applica soglie prive di fonte.

## Limiti e problemi noti

**Verifica la formula prima di citare un risultato.** Per ogni indice esistono più definizioni in dottrina e nella prassi: quella applicata qui, con le fonti e le alternative scartate, è in [docs/kpi/definitions.md](./docs/kpi/definitions.md).

- **Solo stato patrimoniale.** Nessun indice usa il conto economico (art. 2425 c.c.): niente ROE, ROI, EBITDA, posizione finanziaria netta, DSCR.
- **Bilancio abbreviato (art. 2435-bis) e micro (art. 2435-ter) non pienamente supportati.** Non c'è una modalità dedicata; alcuni indici risultano approssimati o «n.d.». I casi sono elencati alla fine di [docs/kpi/definitions.md](./docs/kpi/definitions.md).
- **Quick ratio.** I ratei e risconti attivi restano fuori dal numeratore, per scelta documentata. Tre dei 95 valori di riferimento (i casi golden) usano la lettura opposta e non sono riprodotti: un test ignorato tiene aperta la questione.
- **Scelte reversibili.** Alcune classificazioni (fondi e TFR considerati interamente oltre 12 mesi, trattamento dei crediti verso soci, numeratore degli indici «debiti e ratei») sono decisioni motivate ma discutibili: sono elencate nella tabella «Decisioni» di [docs/kpi/definitions.md](./docs/kpi/definitions.md), con il modo per tornare indietro.
- **I binari della versione 0.4.0 contengono le formule vecchie.** Nomi e risultati di diversi indici sono cambiati dopo quella versione (vedi [CHANGELOG.md](./CHANGELOG.md)). Per avere le formule descritte qui occorre compilare dal sorgente.
- **La pagina di inserimento mostra tutte le voci** dello schema, non solo quelle richieste dagli indici scelti.
- **Attenzione se incolli importi con il punto: `1.234` qui vale 1234.** Un solo punto seguito da esattamente tre cifre è letto come separatore delle migliaia; la versione 0.4.0 lo leggeva come decimale (poco più di uno). La pagina dei risultati lo segnala in alto ed elenca, dopo il riepilogo, ogni importo letto così. Il contrario, `1,234`, è ambiguo e viene rifiutato. Le regole complete sono in [Come si usa](#come-si-usa).
- **Indirizzo fisso.** Il server ascolta sempre su `127.0.0.1:5001`; per cambiarlo occorre ricompilare.
- **Interfaccia solo in italiano.**
- **Nessun salvataggio.** I dati non sono conservati tra una sessione e l'altra e non c'è importazione o esportazione di file. Il pulsante «Stampa PDF» apre la stampa del browser.

## Che cosa calcola

Diciannove indici, tutti dallo stato patrimoniale riclassificato secondo il criterio finanziario:

- **Liquidità:** liquidità corrente, liquidità immediata (quick ratio), liquidità di cassa, capitale circolante netto e sua incidenza sull'attivo.
- **Indebitamento:** indebitamento complessivo (mezzi di terzi / patrimonio netto), indebitamento sul totale attivo, moltiplicatore del capitale proprio, debiti finanziari oltre 12 mesi su patrimonio netto, i due indici «debiti e ratei» (esclusi fondi e TFR) su patrimonio netto e su totale attivo, debiti tributari e previdenziali su attivo.
- **Struttura e copertura:** rigidità ed elasticità degli attivi, copertura degli immobilizzi, copertura delle attività non correnti, patrimonio netto tangibile, incidenza delle attività immateriali e di quelle finanziarie.

Definizioni, formule sui codici di voce e fonti: [docs/kpi/definitions.md](./docs/kpi/definitions.md). Cinque bilanci di fantasia calcolati passo per passo, in modo indipendente dal codice: [docs/kpi/golden-cases.md](./docs/kpi/golden-cases.md).

In più:

- **Controllo di quadratura** al centesimo (attivo = passivo e patrimonio netto) sugli stessi totali usati dagli indici.
- **Stati espliciti:** «n.s.» (non significativo) quando il patrimonio netto è negativo o nullo, «n.d.» (non determinabile) quando il denominatore è nullo. Mai zero o infinito al posto di un valore che non esiste.
- **Avvisi** sui valori negativi e sul segno della riserva negativa per azioni proprie, che viene normalizzato.
- **Note di lettura con fonte:** i testi di [docs/kpi/interpretation.md](./docs/kpi/interpretation.md) sono mostrati nella pagina dei risultati, nella sezione «Come leggerlo» di ogni indice. Tre indici riportano un riferimento settoriale storico (CNDCEC 2019); gli altri sedici non hanno alcuna soglia.

## Schermate

Larghezza 1280 px e 390 px.

### Selezione degli indici

![Pagina di selezione: elenco degli indici raggruppati per categoria, con casella di spunta e descrizione](demo-screenshots/select-kpi-1280.png)

![La stessa pagina di selezione a 390 px](demo-screenshots/select-kpi-390.png)

### Inserimento dei dati

![Pagina di inserimento: voci dello stato patrimoniale raggruppate secondo l'art. 2424 c.c.](demo-screenshots/input-data-1280.png)

![La stessa pagina di inserimento a 390 px](demo-screenshots/input-data-390.png)

### Errori di inserimento

![Pagina di inserimento con il riepilogo degli errori in alto e il messaggio accanto a ogni campo errato](demo-screenshots/input-errors-1280.png)

![Gli stessi errori di inserimento a 390 px](demo-screenshots/input-errors-390.png)

### Risultati

![Pagina dei risultati: valore, formula e avvisi di ogni indice, con l'esito del controllo di quadratura](demo-screenshots/results-1280.png)

![La stessa pagina dei risultati a 390 px](demo-screenshots/results-390.png)

![Risultati a 390 px con indici negli stati «n.s.» e «n.d.»](demo-screenshots/results-states-390.png)

## Installazione e avvio

### Dal sorgente (consigliato)

Servono [Git](https://git-scm.com/) e una toolchain Rust stabile installata con [rustup](https://rustup.rs).

```bash
git clone https://github.com/xh74d82hl/italian-gaap-kpi-analyzer.git
cd italian-gaap-kpi-analyzer
cargo run --release
```

Quando compare `Server running on http://127.0.0.1:5001`, apri quell'indirizzo nel browser. Se la porta 5001 è occupata il programma lo dice ed esce con stato 1.

Per ottenere solo l'eseguibile:

```bash
cargo build --release
./target/release/italian-gaap-kpi-analyzer
```

L'eseguibile è autonomo: template, fogli di stile, Bootstrap e icone sono compilati al suo interno, quindi si può copiare e avviare da qualsiasi cartella.

### Binari precompilati (versione 0.4.0, formule vecchie)

Nella [pagina dei rilasci](https://github.com/xh74d82hl/italian-gaap-kpi-analyzer/releases) ci sono i binari della 0.4.0 per Linux e Windows (non per macOS). **Contengono le formule e l'interfaccia precedenti alla revisione descritta in questo README**: usali solo sapendo che nomi e risultati di diversi indici differiscono. Dettagli in [docs/01_installation.md](./docs/01_installation.md).

## Come si usa

1. Apri `http://127.0.0.1:5001` e scegli gli indici.
2. Inserisci le voci dello stato patrimoniale. Un campo lasciato vuoto vale zero nelle somme; fa eccezione l'indice dei debiti tributari e previdenziali, che risulta «n.d.» se nessuno dei suoi campi è compilato.
   Gli importi si scrivono in notazione italiana:
   - `1234,56`, `1.234,56` e `1.234.567` sono letti come ci si aspetta;
   - `1.234` (un solo punto seguito da esattamente tre cifre) vale 1234 ed è segnalato nella pagina dei risultati;
   - `1234.56` resta un decimale: lì il punto non può separare le migliaia;
   - i decimali sono al massimo due: `1,234`, `150,000`, `0.500` e `1234.567` sono rifiutati, con il modo giusto di scriverli;
   - un importo negativo si scrive con il segno meno davanti (`-1.234,56`), non tra parentesi;
   - sono rifiutati anche la notazione anglosassone (`1,234.56`), più di una virgola, i punti fuori posto (`1.23.456`), la notazione esponenziale (`1e5`), il segno `+`, i simboli di valuta, le lettere, gli spazi e gli apostrofi dentro il numero, e gli importi da 10<sup>15</sup> euro in su.
3. Se un valore non è valido, la pagina torna con un riepilogo degli errori in alto, un messaggio accanto a ogni campo e i valori già digitati.
4. Leggi i risultati: valore, formula, avvisi e controllo di quadratura.
5. Per correggere un importo usa «Modifica dati», per calcolare altri indici «Cambia selezione KPI»: in entrambi i casi gli importi restano come li hai scritti. «Nuova analisi» riparte da zero.
6. Per conservare il risultato usa «Stampa PDF»: apre la stampa del browser, con un foglio di stile dedicato.

## Riservatezza

Il server ascolta solo su `127.0.0.1`, cioè sul tuo computer. Le pagine non caricano nulla da terze parti: Bootstrap e le icone sono dentro l'eseguibile. I dati inseriti non vengono scritti su disco né inviati altrove. Gli importi non compaiono mai negli indirizzi delle pagine, quindi non finiscono nella cronologia, e il browser riceve l'istruzione di non conservare le pagine in cache.

## Test

```bash
cargo test
```

La suite comprende:

- un test che ricalcola ogni indice dalla formula stampata nella pagina e lo confronta con il risultato del programma, così testo e calcolo non possono divergere (`src/app_logic/formulas.rs`);
- test unitari sulle formule, sulla quadratura, sulla lettura degli importi, sui validatori e sulle voci richieste da ciascun indice;
- test «golden»: i cinque bilanci di [docs/kpi/golden-cases.md](./docs/kpi/golden-cases.md), calcolati senza leggere il codice, confrontati con i risultati del programma (`tests/golden/cases.json`);
- test di proprietà: identità e invarianti contabili verificati su bilanci generati (`src/app_logic/property_tests.rs`);
- test del flusso HTTP eseguiti in memoria, senza aprire porte (`tests/http_flow.rs`): pagine, codici di stato, messaggi di errore, conservazione dei valori digitati, assenza di richieste a terze parti.

Un test è ignorato di proposito e documenta una questione aperta: il numeratore del quick ratio.

I controlli eseguiti dalla CI a ogni pull request sono:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all
cargo build --release
```

## Documentazione

- [docs/README.md](./docs/README.md): indice della documentazione (in inglese).
- [docs/kpi/definitions.md](./docs/kpi/definitions.md): definizioni, fonti e decisioni reversibili.
- [docs/kpi/golden-cases.md](./docs/kpi/golden-cases.md): casi di riferimento.
- [CHANGELOG.md](./CHANGELOG.md): che cosa è cambiato rispetto alla 0.4.0.

## Roadmap

Non ancora realizzato:

- interfaccia in italiano e in inglese;
- mapping personalizzabili delle voci;
- indici dal conto economico (art. 2425 c.c.);
- posizione finanziaria netta e indici di sostenibilità del debito;
- varianti dello Z-score di Altman;
- importazione ed esportazione XBRL, CSV e JSON;
- modalità per il bilancio abbreviato;
- altri principi contabili (per esempio IFRS).

## Contribuire

Segnalazioni e proposte: [GitHub Issues](https://github.com/xh74d82hl/italian-gaap-kpi-analyzer/issues). Regole per i contributi, compreso come aggiungere un indice: [docs/04_contributing.md](./docs/04_contributing.md).

## Licenza

MIT: vedi [LICENSE](./LICENSE). Bootstrap e Bootstrap Icons, inclusi in `static/vendor/`, sono distribuiti con le rispettive licenze MIT, presenti nelle loro cartelle.
