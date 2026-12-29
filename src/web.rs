use crate::generator;
use crate::metadata;
use crate::model::ProjectConfig;
use std::io::Read;
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

const INDEX_HTML: &str = include_str!("web_ui.html");

pub fn run_web(port: u16, no_open: bool) -> Result<(), String> {
    let addr = format!("127.0.0.1:{port}");
    let server = Server::http(&addr)
        .map_err(|e| format!("Failed to start web server on http://{addr}: {e}"))?;

    let url = format!("http://{addr}");
    println!("ruspring Web UI running at {url} (Ctrl+C to stop)");
    if !no_open {
        let _ = open::that(&url);
    }

    for req in server.incoming_requests() {
        handle_request(req);
    }
    Ok(())
}

fn handle_request(mut req: Request) {
    let path = req.url().split('?').next().unwrap_or("/").to_string();
    let method = req.method().clone();
    match (method, path.as_str()) {
        (Method::Get, "/") | (Method::Get, "/index.html") => {
            let resp = Response::from_string(INDEX_HTML).with_header(
                Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap(),
            );
            let _ = req.respond(resp);
        }
        (Method::Get, "/api/metadata") => {
            let meta = metadata::load_fast();
            respond_json(req, StatusCode(200), &meta);
        }
        (Method::Post, "/api/sync") => match metadata::fetch_and_cache() {
            Ok(meta) => respond_json(req, StatusCode(200), &meta),
            Err(e) => respond_error(req, StatusCode(502), &e),
        },
        (Method::Post, "/api/preview") => match read_json_body::<ProjectConfig>(&mut req) {
            Ok(cfg) => {
                let files = generator::render_offline_files(&cfg);
                respond_json(req, StatusCode(200), &files);
            }
            Err(e) => respond_error(req, StatusCode(400), &e),
        },
        (Method::Post, "/api/generate") => match read_json_body::<ProjectConfig>(&mut req) {
            Ok(cfg) => match generator::generate_project(&cfg) {
                Ok(report) => respond_json(req, StatusCode(200), &report),
                Err(e) => respond_error(req, StatusCode(500), &e),
            },
            Err(e) => respond_error(req, StatusCode(400), &e),
        },
        (Method::Post, "/api/download") => match read_json_body::<ProjectConfig>(&mut req) {
            Ok(cfg) => match generator::generate_zip_bytes(&cfg) {
                Ok((bytes, _mode)) => {
                    let filename = format!("{}.zip", cfg.artifact_id);
                    let disp = format!("attachment; filename=\"{filename}\"");
                    let resp = Response::from_data(bytes)
                        .with_header(
                            Header::from_bytes(&b"Content-Type"[..], &b"application/zip"[..])
                                .unwrap(),
                        )
                        .with_header(
                            Header::from_bytes(&b"Content-Disposition"[..], disp.as_bytes())
                                .unwrap(),
                        );
                    let _ = req.respond(resp);
                }
                Err(e) => respond_error(req, StatusCode(500), &e),
            },
            Err(e) => respond_error(req, StatusCode(400), &e),
        },
        _ => {
            let _ = req.respond(Response::from_string("Not Found").with_status_code(404));
        }
    }
}

fn read_json_body<T: serde::de::DeserializeOwned>(req: &mut Request) -> Result<T, String> {
    let mut body = String::new();
    req.as_reader()
        .take(2 * 1024 * 1024)
        .read_to_string(&mut body)
        .map_err(|e| format!("Failed to read body: {e}"))?;
    serde_json::from_str(&body).map_err(|e| format!("Invalid JSON: {e}"))
}

fn respond_json<T: serde::Serialize>(req: Request, status: StatusCode, value: &T) {
    let body = serde_json::to_string(value).unwrap_or_else(|_| "{}".to_string());
    let resp = Response::from_string(body)
        .with_status_code(status)
        .with_header(
            Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap(),
        );
    let _ = req.respond(resp);
}

fn respond_error(req: Request, status: StatusCode, msg: &str) {
    let payload = serde_json::json!({ "error": msg });
    respond_json(req, status, &payload);
}
