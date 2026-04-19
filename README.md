# CG Learn

Plataforma de estudo de Computacao Grafica. Backend em Rust, frontend em WebGL + p5.js, comunicacao via WebSocket.

## Atividades

1. **Linhas** — Algoritmo recursivo de subdivisao de ponto medio
2. **Conversao Ciclica de Cores** — Pipeline configuravel RGB <-> YCbCr / HSV / HSL / CMYK
3. **Editor de Pixels** — Canvas p5.js com grid 30x30, pintura e eyedropper

## Como rodar

```bash
cd backend
cargo run
```

Acesse `http://localhost:3000`.

## Docker

```bash
cd docker
docker compose up --build
```

## Estrutura

```
backend/         Rust (axum + tokio + WebSocket)
frontend/
  pages/         HTML das atividades
  src/           JS (WebGL core + cenas)
  shaders/       GLSL (vertex + fragment)
  styles/        CSS
docker/          Dockerfile + compose
```
