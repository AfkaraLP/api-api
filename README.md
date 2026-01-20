# Api Api

![Rust](https://img.shields.io/badge/rust-stable-orange.svg)

Ever get tired of sending the same request to the same URL all the time?  
Ever wish you could just point your HTTP client at one place and quietly tell it “no, seriously, send this *over there*”?

That is Api Api.

Api Api is a tiny, dumb HTTP forwarding service. You send it a request, include a special query parameter that specifies the upstream host, and it forwards the request. Method, headers, body, query string. It then returns the upstream response as-is, including status code and headers.

No routing config. No service discovery. No YAML files breeding in a dark corner. Just HTTP and a parameter.

## What it does not do

- Authentication
- Validation
- Water your plants

## How it works

Api Api listens on a fixed port (default: 8080).  
Every incoming request must include a query parameter that specifies the upstream host:

```
--api-api-url
```

Example request:

```
GET http://localhost:8080/v1/users?--api-api-url=example.com&limit=10
```

Api Api will forward the request to:

```
https://example.com/v1/users?limit=10
```

Everything except the special parameter is preserved.

## Example usage

Forward a GET request:

```
curl "http://localhost:8080/api/data?--api-api-url=api.example.com&id=42"
```

Forward a POST with a body:

```
curl -X POST \
     -H "Content-Type: application/json" \
     -d '{"name":"test"}' \
     "http://localhost:8080/items?--api-api-url=api.example.com"
```

The request body and headers are forwarded upstream. The response comes straight back.

## Building and running

Requirements:
- Rust (stable)
- Cargo

Run locally:

```
cargo run
```

The server will listen on:

```
0.0.0.0:8080
```

## Why this exists

- Why not?

