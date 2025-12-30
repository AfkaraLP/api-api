use actix_web::{
    App, HttpMessage, HttpResponse, HttpServer,
    body::{BodyStream, BoxBody, to_bytes},
    dev::{ServiceRequest, ServiceResponse},
    http::StatusCode,
};
use reqwest::Client;
use std::sync::Arc;

pub const PORT: u16 = 8080;
const API_PARAM_NAME: &str = "--api-api-url";

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let client = Arc::new(Client::new());

    eprintln!("listening on port {PORT}");
    eprintln!("The param name is {API_PARAM_NAME}");

    HttpServer::new(move || {
        let client = client.clone();
        App::new().wrap_fn(move |req, _srv| {
            let client = client.clone();
            async move {
                let res = proxy(req, client).await?;
                Ok(res)
            }
        })
    })
    .bind(("0.0.0.0", PORT))?
    .run()
    .await
}

async fn proxy(
    mut req: ServiceRequest,
    client: Arc<Client>,
) -> actix_web::Result<ServiceResponse<BoxBody>> {
    let uri = req.uri();

    let query_pairs: Vec<(String, String)> =
        url::form_urlencoded::parse(uri.query().unwrap_or("").as_bytes())
            .into_owned()
            .collect();

    let actual_url = query_pairs
        .iter()
        .find(|(k, _)| k == API_PARAM_NAME)
        .map(|(_, v)| v.clone())
        .ok_or_else(|| actix_web::error::ErrorBadRequest("missing api url"))?;

    let filtered_query = query_pairs
        .into_iter()
        .filter(|(k, _)| k != API_PARAM_NAME)
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&");

    let mut full_url = format!("https://{}{}", actual_url, uri.path());
    if !filtered_query.is_empty() {
        full_url.push('?');
        full_url.push_str(&filtered_query);
    }

    let method = reqwest::Method::from_bytes(req.method().as_str().as_bytes())
        .unwrap_or(reqwest::Method::GET);

    let mut headers = Converter::header_map(req.headers().clone());
    headers.remove(reqwest::header::HOST);
    headers.remove(reqwest::header::CONNECTION);
    headers.remove(reqwest::header::CONTENT_LENGTH);

    let payload = req.take_payload();
    let body = to_bytes(BodyStream::new(payload))
        .await
        .map_err(|e| actix_web::error::ErrorBadRequest(e))?;

    let upstream = client
        .request(method, full_url)
        .headers(headers)
        .body(body)
        .send()
        .await
        .map_err(actix_web::error::ErrorBadGateway)?;

    let status = upstream.status();
    let headers = upstream.headers().clone();

    let resp_body = upstream
        .bytes()
        .await
        .map_err(actix_web::error::ErrorBadGateway)?;

    let mut response = HttpResponse::build(StatusCode::from_u16(status.as_u16()).unwrap());
    for (k, v) in headers.iter() {
        if let (Ok(name), Ok(value)) = (
            actix_web::http::header::HeaderName::from_bytes(k.as_str().as_bytes()),
            actix_web::http::header::HeaderValue::from_bytes(v.as_bytes()),
        ) {
            response.append_header((name, value));
        }
    }
    Ok(req.into_response(response.body(resp_body)))
}

pub struct Converter;

impl Converter {
    fn header_map(map: actix_web::http::header::HeaderMap) -> reqwest::header::HeaderMap {
        let mut out = reqwest::header::HeaderMap::new();
        for (name, value) in map.iter() {
            if let (Ok(n), Ok(v)) = (
                reqwest::header::HeaderName::from_bytes(name.as_str().as_bytes()),
                reqwest::header::HeaderValue::from_bytes(value.as_bytes()),
            ) {
                out.insert(n, v);
            }
        }
        out
    }
}
