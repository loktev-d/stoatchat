# zz: the events (bonfire) image from a binary built by .github/workflows/zz-api.yml,
# same runtime as upstream crates/bonfire/Dockerfile
FROM debian:13 AS debian

FROM gcr.io/distroless/cc-debian13:nonroot
COPY revolt-bonfire ./
COPY --from=debian /usr/bin/uname /usr/bin/uname

EXPOSE 14703
USER nonroot
CMD ["./revolt-bonfire"]
