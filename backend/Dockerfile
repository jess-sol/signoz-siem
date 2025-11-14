# build stage
FROM rust:1.69 as build-stage
WORKDIR /app
COPY backend/ .
COPY schemas/ /schemas
RUN cargo build --release

# production stage
FROM debian:buster-slim as production-stage
COPY --from=build-stage /app/target/release/backend /usr/local/bin/backend
EXPOSE 8080
CMD ["/usr/local/bin/backend", "serve"]
