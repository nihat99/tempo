use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");

    if env::var_os("CARGO_FEATURE_RETH").is_none() {
        return;
    }

    let identities = [
        (
            "TEMPO_MAINNET_NETWORK_IDENTITY",
            "mainnet-network-identity.json",
        ),
        (
            "TEMPO_TESTNET_NETWORK_IDENTITY",
            "testnet-network-identity.json",
        ),
    ];
    // Searched only when a file has no `<NAME>_PATH` override: a build outside the
    // repository, such as a vendored git dependency in a Nix sandbox, has no root to find.
    let mut root = None::<PathBuf>;

    for (name, file) in identities {
        let path_var = format!("{name}_PATH");
        println!("cargo::rerun-if-env-changed={path_var}");
        let path = match env::var_os(&path_var) {
            Some(path) => PathBuf::from(path),
            None => root
                .get_or_insert_with(|| {
                    let manifest_dir = PathBuf::from(
                        env::var_os("CARGO_MANIFEST_DIR")
                            .expect("Cargo sets the manifest directory"),
                    );
                    manifest_dir
                        .ancestors()
                        .find(|dir| identities.iter().all(|(_, file)| dir.join(file).is_file()))
                        .map(Path::to_path_buf)
                        .expect(
                            "network identity files must exist at the repository root, or be \
                             given by TEMPO_MAINNET_NETWORK_IDENTITY_PATH and \
                             TEMPO_TESTNET_NETWORK_IDENTITY_PATH",
                        )
                })
                .join(file),
        };
        println!("cargo::rerun-if-changed={}", path.display());
        let json = fs::read_to_string(&path).unwrap_or_else(|err| {
            panic!(
                "network identity file {} must be readable: {err}",
                path.display()
            )
        });
        // Cargo build directives must fit on a single line.
        let json = json.lines().collect::<String>();
        println!("cargo::rustc-env={name}={json}");
    }
}
