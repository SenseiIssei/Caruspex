# From the top folder of the repository:
#   docker build -f tools/report-receiver/Dockerfile -t caruspex-report-receiver .
FROM rust:1-alpine AS build
RUN apk add --no-cache musl-dev gcc make
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p caruspex-report-receiver \
    && cp target/release/caruspex-report-receiver /receiver

# Nothing but the program: no shell, no packages that need updates.
FROM scratch
COPY --from=build /receiver /receiver
USER 65534:65534
ENTRYPOINT ["/receiver", "/config"]
