use italian_gaap_kpi_analyzer::{build_router, BIND_ADDRESS};

#[tokio::main]
async fn main() {
    let app = build_router();

    let listener = match tokio::net::TcpListener::bind(BIND_ADDRESS).await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!(
                "Impossibile avviare il server su http://{BIND_ADDRESS}: {error}\n\
                 La porta 5001 potrebbe essere già in uso. Chiudi l'istanza precedente e riprova."
            );
            std::process::exit(1);
        }
    };

    println!("Server running on http://{BIND_ADDRESS}");
    if let Err(error) = axum::serve(listener, app).await {
        eprintln!("Errore del server: {error}");
        std::process::exit(1);
    }
}
