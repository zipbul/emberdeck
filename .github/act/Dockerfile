FROM ghcr.io/catthehacker/ubuntu:runner-24.04@sha256:aa2ee23779c77a5863478ff51176c99de7b0b99cf02d88586527f50ff5a18420
ENV RUSTUP_HOME=/home/runner/.rustup CARGO_HOME=/home/runner/.cargo
ENV PATH=/home/runner/.cargo/bin:$PATH
COPY --chown=runner:runner rust-toolchain.toml /home/runner/toolchain/rust-toolchain.toml
WORKDIR /home/runner/toolchain
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none --no-modify-path \
    && rustup toolchain install \
    && rm -rf /home/runner/toolchain
WORKDIR /home/runner
