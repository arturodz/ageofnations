# The game server only: docker build -t aon-server . && docker run -d --restart=always -p 4655:4655/udp -v aon:/data aon-server
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
RUN cargo build --release --locked -p server

FROM debian:bookworm-slim
COPY --from=build /src/target/release/server /usr/local/bin/server
RUN useradd -r aon && install -d -o aon /data
USER aon
VOLUME /data
EXPOSE 4655/udp
# Ratings are saved as they change, so there is nothing to wait for.
STOPSIGNAL SIGKILL
CMD ["server", "4655", "/data/ratings.bin"]
