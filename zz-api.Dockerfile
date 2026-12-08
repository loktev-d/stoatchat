# zz: the API image from a binary built by .github/workflows/zz-api.yml,
# same runtime as upstream crates/delta/Dockerfile
FROM debian:13 AS debian

FROM gcr.io/distroless/cc-debian13:nonroot
COPY revolt-delta ./
COPY --from=debian /usr/bin/uname /usr/bin/uname

EXPOSE 14702
ENV ROCKET_ADDRESS=0.0.0.0
USER nonroot
CMD ["./revolt-delta"]
