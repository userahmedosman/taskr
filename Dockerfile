# Stage 1 : Build
FROM rust:1-slim-bookworm AS builder
WORKDIR /app

# DEPENDENCY caching
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src

# REAL CODE
COPY src/migrations ./src/migrations
COPY src ./src

# TOUCH
RUN touch src/main.rs && cargo build --release

# Stage 2: run
FROM debian:bookworm-slim

#  CA certificates
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# never run as root inside a container
RUN useradd --system --no-create-home taskr
USER taskr

# COPY the compiled binary out of the builder
COPY --from=builder /app/target/release/taskr /usr/local/bin/taskr

# DEFAULT PORT
ENV PORT=7878
EXPOSE 7878

CMD ["taskr"]