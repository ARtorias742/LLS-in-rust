# syntax=docker/dockerfile:1
FROM rust:1.82-slim AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && printf 'fn main() {}\n' > src/main.rs && cargo build --release --locked
COPY . .
RUN touch src/main.rs && cargo build --release --locked

FROM debian:bookworm-slim
RUN useradd --create-home --shell /usr/sbin/nologin app
COPY --from=build /src/target/release/lls-in-rust /usr/local/bin/lls-in-rust
USER app
ENTRYPOINT ["lls-in-rust"]
CMD ["--help"]
