# Security

## Reporting a vulnerability

Report a vulnerability privately through the repository's Security tab, "Report a vulnerability". Do not open a
public issue for it.

## Verifying a release

Each file of a release carries a GitHub artifact attestation made by the release workflow. Verify a downloaded file
with:

```sh
gh attestation verify emberdeck-x86_64-unknown-linux-musl.tar.xz --repo zipbul/emberdeck \
  --signer-workflow zipbul/emberdeck/.github/workflows/release.yml --source-ref refs/tags/vX.Y.Z
```
