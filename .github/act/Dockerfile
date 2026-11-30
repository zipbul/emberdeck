FROM ghcr.io/catthehacker/ubuntu:runner-24.04@sha256:aa2ee23779c77a5863478ff51176c99de7b0b99cf02d88586527f50ff5a18420
ENV RUSTUP_HOME=/home/runner/.rustup CARGO_HOME=/home/runner/.cargo
ENV PATH=/home/runner/.cargo/bin:$PATH
COPY --chown=runner:runner rust-toolchain.toml /home/runner/toolchain/rust-toolchain.toml
WORKDIR /home/runner/toolchain
RUN case "$(dpkg --print-architecture)" in \
        amd64) target=x86_64-unknown-linux-gnu sha=b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55 ;; \
        arm64) target=aarch64-unknown-linux-gnu sha=9f608c142e0e38a78957d0661ba1dfaf0b6fb37184cfaa4b9a0aa57af6184282 ;; \
        *) echo "rustup-init has no build for $(dpkg --print-architecture)" >&2; exit 1 ;; \
    esac \
    && curl --proto '=https' --tlsv1.2 -sSf -o /tmp/rustup-init "https://static.rust-lang.org/rustup/archive/1.29.3/$target/rustup-init" \
    && echo "$sha  /tmp/rustup-init" | sha256sum --check --strict \
    && chmod +x /tmp/rustup-init \
    && /tmp/rustup-init -y --profile minimal --default-toolchain none --no-modify-path \
    && rm /tmp/rustup-init \
    && rustup toolchain install \
    && rm -rf /home/runner/toolchain
WORKDIR /home/runner
