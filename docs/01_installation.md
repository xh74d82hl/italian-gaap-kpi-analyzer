# Installation

The application is a Rust web server (Axum + Askama) that runs on your own computer. It needs no database, no configuration file and no environment variable.

## Option 1: run from source (recommended)

This is the only way to get the current formulas and interface.

1.  **Install a stable Rust toolchain** with [rustup](https://rustup.rs):

    *   **macOS/Linux:**
        ```bash
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
        ```
    *   **Windows:** download and run `rustup-init.exe` from [rustup.rs](https://rustup.rs).

    Check it:
    ```bash
    rustc --version
    cargo --version
    ```

2.  **Clone the repository:**
    ```bash
    git clone https://github.com/xh74d82hl/italian-gaap-kpi-analyzer.git
    cd italian-gaap-kpi-analyzer
    ```

3.  **Build and start:**
    ```bash
    cargo run --release
    ```
    The first build downloads the crates listed in `Cargo.toml`, so it needs network access. When `Server running on http://127.0.0.1:5001` appears, open that address in your browser.

To build once and start the executable directly:

```bash
cargo build --release
./target/release/italian-gaap-kpi-analyzer
```

On Windows the executable is `target\release\italian-gaap-kpi-analyzer.exe`.

The executable is self-contained: templates, stylesheets, Bootstrap and the icon font are compiled into it. It can be copied anywhere and started from any folder, and its pages load nothing from other hosts.

## Option 2: pre-built binaries of version 0.4.0 (old formulas)

The [GitHub Releases page](https://github.com/xh74d82hl/italian-gaap-kpi-analyzer/releases) has binaries of version 0.4.0 for **Linux and Windows**. No macOS binary is published.

**These binaries contain the formulas and the interface from before the formula audit.** The names and results of several KPIs differ from what the READMEs and `docs/kpi/definitions.md` describe; the [changelog](../CHANGELOG.md) lists the differences. Use Option 1 if you need the current formulas.

1.  Download the archive for your system (`kpi_cee-linux.tar.gz` or `kpi_cee-windows.zip`).
2.  Extract it and start the executable:
    *   **Linux:** `tar -xzvf kpi_cee-linux.tar.gz`, then `cd kpi_cee && ./kpi_cee`
    *   **Windows:** extract `kpi_cee-windows.zip` and run `italian-gaap-kpi-analyzer.exe`
3.  Open `http://127.0.0.1:5001` in your browser.

## If the port is taken

The server always listens on `127.0.0.1:5001`; the address cannot be changed without rebuilding. If the port is already in use, the program prints a message and exits with status 1. Close the other instance, or free the port, and start again.
