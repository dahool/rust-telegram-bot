use axum::{
    extract::Query,
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Router,
};
use serde::Deserialize;
use std::env;
use std::net::SocketAddr;

// Estructura para mapear el query string (?message=...)
#[derive(Deserialize)]
struct SendQuery {
    message: String,
}

#[tokio::main]
async fn main() {
    // 1. Leer y validar variables de entorno
    let port: u16 = env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse()
        .expect("PORT debe ser un número válido");

    // Validamos que existan las credenciales de Telegram al iniciar
    if env::var("TELEGRAM_BOT_TOKEN").is_err() || env::var("TELEGRAM_CHAT_ID").is_err() {
        panic!("ERROR: Las variables TELEGRAM_BOT_TOKEN y TELEGRAM_CHAT_ID son obligatorias.");
    }

    // 2. Definir rutas
    let app = Router::new().route("/send", get(handle_send));

    // 3. Iniciar el servidor
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("Servidor escuchando en http://{}", addr);
    
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// Handler para GET /send?message=...
async fn handle_send(Query(query): Query<SendQuery>) -> impl IntoResponse {
    let token = env::var("TELEGRAM_BOT_TOKEN").unwrap();
    let chat_id = env::var("TELEGRAM_CHAT_ID").unwrap();

    // Construir la URL de la API de Telegram
    let url = format!("https://api.telegram.org/bot{}/sendMessage", token);

    // Cuerpo de la petición para Telegram
    let payload = serde_json::json!({
        "chat_id": chat_id,
        "text": query.message
    });

    // Enviar petición usando reqwest
    let client = reqwest::Client::new();
    match client.post(&url).json(&payload).send().await {
        Ok(response) => {
            if response.status().is_success() {
                (StatusCode::OK, "Mensaje enviado a Telegram correctamente.".to_string())
            } else {
                let err_text = response.text().await.unwrap_or_default();
                (StatusCode::BAD_GATEWAY, format!("Error de Telegram: {}", err_text))
            }
        }
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error al conectar con Telegram: {}", err),
        ),
    }
}