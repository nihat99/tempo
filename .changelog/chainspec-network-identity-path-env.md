---
tempo-chainspec: patch
---

The build script reads the network identity files from `TEMPO_MAINNET_NETWORK_IDENTITY_PATH` and `TEMPO_TESTNET_NETWORK_IDENTITY_PATH` when they are set, and only searches above `CARGO_MANIFEST_DIR` for the ones that are not, so the crate builds outside the repository, for example as a git dependency in a Nix sandbox.
