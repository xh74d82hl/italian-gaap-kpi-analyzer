# Installation Guide

There are two ways to get KPI CEE running on your system. The application is a Rust web server (Axum + Askama); Python is not required.

## Option 1: Using Pre-built Executables (Recommended for most users)

Pre-built binaries for **Linux and Windows** are available from the [GitHub Releases page](https://github.com/xh74d82hl/italian-gaap-kpi-analyzer/releases). The current release workflow builds only these two native targets; no macOS binaries are published.

1.  Navigate to the Releases page.
2.  Download the archive for your operating system (`kpi_cee-linux.tar.gz` or `kpi_cee-windows.zip`).
3.  Extract the archive.
4.  Run the executable found within the extracted folder:
    *   **Linux:** `tar -xzvf kpi_cee-linux.tar.gz`, then `cd kpi_cee && ./kpi_cee`
    *   **Windows:** extract `kpi_cee-windows.zip` and run `italian-gaap-kpi-analyzer.exe`

    The binary is self-contained: templates are compiled in and the CSS is embedded with `include_str!`, so no template or `static/` directory is needed next to it. It can be launched from any working directory.

5.  Open your browser at `http://127.0.0.1:5001`.

If port 5001 is already in use, the process prints a friendly message and exits with status 1 instead of panicking. Close the previous instance (or free the port) and start it again.

## Option 2: Running from Source Code (For developers or users comfortable with Rust)

This method requires a stable Rust toolchain. The recommended installer is [rustup](https://rustup.rs).

1.  **Install Rust (stable):**

    *   **macOS/Linux:**
        ```bash
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
        ```
    *   **Windows:** download and run `rustup-init.exe` from [rustup.rs](https://rustup.rs).

    Verify the installation:
    ```bash
    rustc --version
    cargo --version
    ```

2.  **Clone the repository:**
    ```bash
    git clone https://github.com/xh74d82hl/italian-gaap-kpi-analyzer.git
    cd italian-gaap-kpi-analyzer
    ```

3.  **Run the application:**
    ```bash
    cargo run
    ```
    Cargo fetches the dependencies listed in `Cargo.toml` and starts the server. The application is then accessible at `http://127.0.0.1:5001` in your web browser.

    No virtual environment, `pip`/`uv` install step, or `SECRET_KEY` environment variable is needed.

For production-style use, build an optimized binary once and run it directly:

```bash
cargo build --release
./target/release/italian-gaap-kpi-analyzer
```

On Windows the binary is `target\release\italian-gaap-kpi-analyzer.exe`.
