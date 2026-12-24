<!-- An English version of this README is available here: [README.en.md](./README.en.md) -->

# italian-gaap-kpi-analyzer (Calcolatore KPI per Bilanci Italiani) - Versione 0.4.0

An English version of this README is available here: [README.en.md](./README.en.md)

<!-- Badge: Licenza, Versione Rust, Framework Axum -->
![Licenza](https://img.shields.io/github/license/xh74d82hl/italian-gaap-kpi-analyzer)
![Versione Rust](https://img.shields.io/badge/rust-2021%20edition-orange)
![Axum](https://img.shields.io/badge/axum-0.7-blue)

**Un'applicazione web per calcolare gli Indicatori Chiave di Prestazione (KPI) da bilanci conformi ai principi contabili italiani (OIC, formato CEE).**

## Indice
- [Informazioni sul Progetto](#informazioni-sul-progetto)
- [Funzionalità](#funzionalità)
- [Screenshot Dimostrativi](#screenshot-dimostrativi)
- [Guida all'Installazione](#guida-allinstallazione)
- [Come si Usa](#come-si-usa)
- [Creare il Proprio Eseguibile](#creare-il-proprio-eseguibile)
- [Documentazione](#documentazione)
- [Dipendenze](#dipendenze)
- [Licenza](#licenza)
- [Contribuire](#contribuire)
- [Sviluppo](#sviluppo)
- [CI/CD Pipeline (Controlli e Rilasci Automatici)](#cicd-pipeline-controlli-e-rilasci-automatici)
- [Roadmap / Sviluppi Futuri](#roadmap--sviluppi-futuri)
- [Contatti](#contatti)

## Informazioni sul Progetto

KPI CEE è uno strumento web scritto in Rust (Axum + Askama) pensato per analisti finanziari, commercialisti, studenti e imprenditori. Semplifica l'analisi dei bilanci calcolando automaticamente i principali indicatori finanziari (KPI) secondo la struttura definita dal Codice Civile Italiano (Art. 2424 - formato CEE).

Il progetto è open source, gratuito da usare, modificare e distribuire. Usalo come strumento di apprendimento, calcolatore rapido o adattalo alle tue esigenze!

## Funzionalità

- **Conformità ai Principi Contabili Italiani (OIC):** Strutturato secondo il formato CEE ufficiale.
- **19 KPI disponibili:** Current Ratio, Quick Ratio, Cash Ratio, Debt to Equity, Debt Ratio, Working Capital, indici di rigidità ed elasticità, copertura delle immobilizzazioni, patrimonio netto tangibile e altri ancora.
- **Interfaccia Web Intuitiva:** Seleziona facilmente i KPI e inserisci i dati di bilancio.
- **Risultati Dettagliati:** Visualizza il valore di ogni KPI con una breve descrizione dell'indicatore e l'esito del controllo di quadratura del bilancio.
- **Esportazione PDF:** Il pulsante "Stampa PDF" apre la finestra di stampa del browser, da cui puoi salvare la pagina dei risultati in PDF.
- **Binario autonomo:** CSS e template sono compilati dentro l'eseguibile, che non richiede file esterni.

## Screenshot Dimostrativi

Di seguito alcuni screenshot che illustrano le principali funzionalità e il flusso di lavoro dell'applicazione:

*I dati utilizzati negli screenshot sono disponibili nella cartella `demo-screenshots/data`.*

### Selezione KPI

![Screenshot della pagina di selezione KPI, con l'elenco degli indicatori disponibili](demo-screenshots/selezione%20kpi.png)
*Scegli quali KPI calcolare dall'elenco disponibile.*

### Selezione KPI (Scorrimento)

![Screenshot della pagina di selezione KPI dopo lo scorrimento, con più opzioni visibili](demo-screenshots/selezione%20kpi_1.png)
*Vista della pagina di selezione KPI dopo aver effettuato lo scroll per vedere più opzioni.*

### Inserimento Dati

![Screenshot della pagina di inserimento dati, dove l'utente inserisce i dati di bilancio](demo-screenshots/inserimento%20dati.png)
*Inserisci i dati di bilancio richiesti per il calcolo dei KPI.*

### Risultati

![Screenshot della pagina dei risultati, con i KPI calcolati e le relative interpretazioni](demo-screenshots/risultati.png)
*Visualizza i KPI calcolati e le relative interpretazioni.*

## Guida all'Installazione

Ci sono due modi principali per utilizzare KPI CEE:

### 1. Utilizzo dei Rilasci Precompilati (Windows & Linux)

Scarica i binari già pronti per Windows e Linux. Il workflow di rilascio attuale produce solo build native per questi due sistemi: non sono disponibili binari precompilati per macOS, per cui su macOS occorre eseguire dal codice sorgente (vedi sotto).

1. Vai alla **[pagina dei rilasci](https://github.com/xh74d82hl/italian-gaap-kpi-analyzer/releases)**.
2. Scarica l'archivio per il tuo sistema operativo (es. `kpi_cee-windows.zip` o `kpi_cee-linux.tar.gz`).
3. Estrai l'archivio.
4. Avvia l'eseguibile: su Linux `kpi_cee` nella cartella estratta `kpi_cee/`, su Windows `italian-gaap-kpi-analyzer.exe`. Non servono altri file: template e CSS sono inclusi nel binario.
5. Apri il browser su `http://127.0.0.1:5001`.

Per istruzioni dettagliate e specifiche per il sistema operativo, consulta la **[Guida all'Installazione nei Docs](./docs/01_installation.md)**.

### 2. Esecuzione dal Codice Sorgente (Consigliato per macOS, valido anche per Windows/Linux)

Questo metodo offre maggiore flessibilità, permette di ricevere gli ultimi aggiornamenti ed è ideale se vuoi vedere o modificare il codice.

#### Installazione di Rust

Il progetto richiede un toolchain Rust stabile. Il modo consigliato per installarlo è [`rustup`](https://rustup.rs):

- **macOS/Linux:**

    ```bash
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    ```

- **Windows:** scarica ed esegui `rustup-init.exe` dalla pagina [rustup.rs](https://rustup.rs).

Dopo l'installazione verifica che tutto funzioni:

```bash
rustc --version
cargo --version
```

Non sono richiesti Python, ambienti virtuali, `pip`, `uv` o variabili d'ambiente come `SECRET_KEY`.

#### Passaggi di Setup

1. **Prerequisiti:**
    - **Rust stabile** installato tramite [rustup](https://rustup.rs).
    - **Git:** Per clonare il repository ([Guida all'installazione di Git](https://git-scm.com/book/en/v2/Getting-Started-Installing-Git)).

2. **Clona il repository:**

    ```bash
    git clone https://github.com/xh74d82hl/italian-gaap-kpi-analyzer.git
    cd italian-gaap-kpi-analyzer
    ```

3. **Avvia l'applicazione:**

    ```bash
    cargo run
    ```

    Cargo scarica e compila automaticamente le dipendenze dichiarate in `Cargo.toml`. Al termine il server si mette in ascolto su `http://127.0.0.1:5001`: apri il browser su quell'indirizzo.

    Se la porta 5001 è già occupata, il processo mostra un messaggio esplicativo e termina con stato 1 invece di andare in panic.

Per ulteriori dettagli, consulta la **[Guida all'Installazione per l'Esecuzione dal Sorgente](./docs/01_installation.md#option-2-running-from-source-code)**.

## Come si Usa

1. Dopo aver avviato l'applicazione, apri il browser e vai su `http://127.0.0.1:5001`.
2. Seleziona i KPI che vuoi calcolare dall'elenco (19 disponibili).
3. Inserisci i dati di bilancio richiesti nella pagina `/input`.
4. Invia il modulo: i KPI calcolati e le relative descrizioni vengono mostrati nella pagina dei risultati.
5. Opzionalmente, salva i risultati in PDF con il pulsante "Stampa PDF" (stampa del browser).

Il flusso delle pagine è: `/` (selezione KPI) → `POST /input` → `/input` (dati di bilancio) → `POST /calculate` → pagina dei risultati. Una richiesta `GET /calculate` reindirizza alla home. Se non viene selezionato alcun KPI viene mostrata una pagina di errore con un messaggio esplicativo.

## Creare il Proprio Eseguibile

Se hai modificato il codice o vuoi creare un binario personalizzato, compila in modalità release:

```bash
cargo build --release
```

Il binario viene prodotto in `target/release/italian-gaap-kpi-analyzer` (su Windows `target/release/italian-gaap-kpi-analyzer.exe`). È autocontenuto: può essere copiato e avviato da qualsiasi directory.

Istruzioni dettagliate sono disponibili nella **[Guida alla compilazione dai sorgenti](./docs/02_building_from_source.md)**.

## Documentazione

Per informazioni più approfondite, inclusa la struttura del progetto e le linee guida per contribuire, visita la nostra **[Documentazione](./docs/README.md)**.

## Dipendenze

- Rust (edizione 2021) con toolchain stabile via [rustup](https://rustup.rs)
- [Axum](https://github.com/tokio-rs/axum) 0.7 (server HTTP)
- [Askama](https://github.com/askama-rs/askama) 0.12 (template compilati)
- [Tokio](https://github.com/tokio-rs/tokio) (runtime asincrono), `serde` e `url`
- `Cargo.toml` dichiara anche altre crate (`chrono`, `validator`, `thiserror`, `anyhow`) che il codice attuale non usa: Cargo lo segnala con un avviso durante la compilazione

## Licenza

Questo progetto è distribuito secondo i termini descritti nel file [LICENSE](./LICENSE).

## Contribuire

Contributi, suggerimenti e segnalazioni di bug sono benvenuti! Consulta la nostra **[Guida per i contributori](./docs/04_contributing.md)** per maggiori dettagli.

## Sviluppo

Se vuoi contribuire o modificare il codice:

- Segui i passaggi della sezione "Esecuzione dal Codice Sorgente" per installare il toolchain Rust.
- Esegui i test con Cargo:

    ```bash
    cargo test
    ```

    La suite copre il calcolatore KPI, il controllo di quadratura del bilancio, i validatori e i requisiti dei KPI. La vecchia suite Python è stata rimossa dal repository (resta nella cronologia Git).

- Prima di inviare una modifica, formatta e verifica il codice:

    ```bash
    cargo fmt --all -- --check
    cargo clippy --all-targets -- -D warnings
    cargo test --all
    ```

    Sono gli stessi controlli eseguiti dalla CI (`cargo fmt` senza `--check` applica la formattazione).

## CI/CD Pipeline (Controlli e Rilasci Automatici)

- **Controlli ([ci.yml](./.github/workflows/ci.yml)):** a ogni pull request e a ogni push su `main` e `xh74d82hl/dev` GitHub Actions esegue `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all` e una compilazione `cargo build --release`.
- **Rilasci ([release.yml](./.github/workflows/release.yml)):** quando viene pubblicato un tag di versione nel formato `v*.*.*` (es. `v0.4.0`) GitHub Actions compila i binari nativi per Windows e Linux e crea un nuovo rilascio GitHub. Un tag con trattino (es. `v0.5.0-rc.1`) viene pubblicato come pre-release. Il rilascio non viene creato nei fork.

Gli archivi pubblicati contengono il solo eseguibile, senza template o file statici esterni. 

## Roadmap / Sviluppi Futuri

Funzionalità e miglioramenti previsti:
- Mostrare nella pagina dei risultati le note di interpretazione già presenti nella configurazione dei KPI
- Supporto multilingua (italiano/inglese): oggi l'interfaccia è solo in italiano
- Possibile supporto per altri standard di bilancio (es. IFRS)
- Più mapping e possibilità di standardizzarli per vari casi d'uso
- Mapping personalizzabili dall'utente (l'utente può implementare la propria logica di mapping se necessario)

## Contatti

Per domande, supporto o suggerimenti, apri una issue sulla [pagina GitHub Issues](https://github.com/xh74d82hl/italian-gaap-kpi-analyzer/issues) o contatta il maintainer tramite l'email indicata nel profilo del repository.
