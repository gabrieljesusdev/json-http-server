use axum::{
    Json, Router,
    handler::Handler,
    response::IntoResponse,
    routing::{MethodRouter, delete, get, patch, post, put},
};

use crate::{
    files_manager,
    models::{HttpMethod, ServerFile},
};

pub async fn start_server(routes_file: &str, port: &Option<u16>, host: &Option<String>) {
    let routes: Vec<ServerFile> = match files_manager::read_json(routes_file) {
        Ok(v) => v,
        Err(_) => {
            eprintln!("❌ | Failed to read routes file, should be not exist or invalid JSON",);
            std::process::exit(1);
        }
    };

    let mut app = Router::new().fallback(not_found_request_handler);
    for route in routes {
        let status_code = get_status_code(route.response.status);
        let body = route.response.body.clone();
        let path = route.path.clone();

        app = app.route(
            &path,
            make_request_handle(route.method, move || {
                let body = body.clone();
                async move { (status_code, Json(body)) }
            }),
        );
    }

    let host = host.clone().unwrap_or_else(|| "127.0.0.1".to_string());
    let port = port.unwrap_or(8080);

    let bind_address = format!("{}:{}", host, port);

    let listener = match tokio::net::TcpListener::bind(&bind_address).await {
        Ok(listener) => listener,
        Err(e) => {
            println!("Error binding server to {}: {}", bind_address, e);
            return;
        }
    };

    println!("✅ | Server is running on {}:{}", host, port);

    if let Err(e) = axum::serve(listener, app).await {
        println!("Server error: {}", e);
    }
}

fn make_request_handle<H, T>(method: HttpMethod, handler: H) -> MethodRouter
where
    H: Handler<T, ()> + Clone + Send + Sync + 'static,
    T: 'static,
{
    match method {
        HttpMethod::GET => get(handler),
        HttpMethod::POST => post(handler),
        HttpMethod::PUT => put(handler),
        HttpMethod::PATCH => patch(handler),
        HttpMethod::DELETE => delete(handler),
    }
}

fn get_status_code(status: u16) -> axum::http::StatusCode {
    axum::http::StatusCode::from_u16(status)
        .unwrap_or(axum::http::StatusCode::INTERNAL_SERVER_ERROR)
}

async fn not_found_request_handler() -> impl IntoResponse {
    (
        axum::http::StatusCode::NOT_FOUND,
        Json(serde_json::json!({
            "message": "Route not found",
            "statusCode": 404
        })),
    )
}
