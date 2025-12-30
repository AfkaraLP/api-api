# Api Api

![Rust](https://img.shields.io/badge/rust-stable-orange.svg)
![Actix](https://img.shields.io/badge/actix--web-4.x-blue.svg)
![Reqwest](https://img.shields.io/badge/reqwest-0.11-green.svg)
![HTTP](https://img.shields.io/badge/http-yes-critical.svg)
![HTTPS](https://img.shields.io/badge/https-probably-success.svg)
![Cargo](https://img.shields.io/badge/cargo-builds%20eventually-yellow.svg)
![Status](https://img.shields.io/badge/status-works%20on%20my%20machine-important.svg)
![Architecture](https://img.shields.io/badge/architecture-vibes-blueviolet.svg)
![Config](https://img.shields.io/badge/config-none%20whatsoever-lightgrey.svg)
![YAML](https://img.shields.io/badge/yaml-mercifully%20absent-success.svg)
![Dependencies](https://img.shields.io/badge/dependencies-somewhat%20reasonable-brightgreen.svg)
![Memory Safety](https://img.shields.io/badge/memory%20safety-extremely%20yes-green.svg)
![Thread Safety](https://img.shields.io/badge/thread%20safety-also%20yes-green.svg)
![Async](https://img.shields.io/badge/async-inevitable-blue.svg)
![Streams](https://img.shields.io/badge/streams-weaponized-orange.svg)
![Ownership](https://img.shields.io/badge/ownership-enforced-red.svg)
![Borrow Checker](https://img.shields.io/badge/borrow%20checker-unforgiving-critical.svg)
![Errors](https://img.shields.io/badge/errors-explicitly%20suffered-red.svg)
![Panics](https://img.shields.io/badge/panics-avoided%20mostly-yellow.svg)
![Proxy](https://img.shields.io/badge/proxy-kind%20of-blue.svg)
![Reverse Proxy](https://img.shields.io/badge/reverse%20proxy-technically-purple.svg)
![Production Ready](https://img.shields.io/badge/production-ready%20enough-orange.svg)
![Tests](https://img.shields.io/badge/tests-you%20write%20them-lightgrey.svg)
![Docs](https://img.shields.io/badge/docs-this%20file-blue.svg)
![Maintenance](https://img.shields.io/badge/maintenance-vibes--based-inactive.svg)
![Bus Factor](https://img.shields.io/badge/bus%20factor-1-critical.svg)
![Scope](https://img.shields.io/badge/scope-creep%20resistant-success.svg)
![Opinionated](https://img.shields.io/badge/opinionated-nope-lightgrey.svg)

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

