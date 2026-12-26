# SaeOS ratconf

Kernel configuration and feature selection for [SaeOS](https://github.com/sae-os/distribution).

## Nix

On x86_64-linux and aarch64-linux, install with `nix profile install github:sae-os/ratconf`.
From a standalone checkout, run:

```sh
nix build
./result/bin/ratconf --help
nix flake check
nix develop -c cargo test --locked
```

## Standalone use

From a separate Ratconf checkout with current stable Rust, run:

```sh
cargo test --locked
cargo install --locked --path .
```

From the distribution root, these commands use the same configuration:

```sh
ratconf features
ratconf --root sources/kernel --config "$PWD/.config" features
ratconf --root sources/kernel check
```

The root defaults to the current directory. Its SBuild.toml can list
`config.roots` or describe a module with `[module]` and configuration
files or children. Both discovery and feature validation use those roots.

Relative `--config` paths resolve under the selected root. The default is
`.config`. To start a new configuration from option defaults, run
`ratconf --root sources/kernel --config local.toml olddefconfig`.
The parent directory must exist. Saves also write `local.toml.cargo.toml`.
Before replacing an existing configuration, `randconfig` backs it up
as `local.toml.old`.

`features` and `savedefconfig` fail if an explicitly selected file is missing.
`savedefconfig` writes `defconfig.toml` under the root. The `defconfig` and
`tinyconfig` commands require a matching TOML preset in the root's
`configs/` directory. Run `ratconf --help` for all commands.

## Distribution development

Follow the [distribution build guide](https://github.com/sae-os/distribution/blob/main/docs/build.md).
Edit this project at `sources/ratconf` and run the following from the distribution root.

```sh
make defconfig
cargo test -p ratconf
```

Run `reuse lint` here. Send patches to saeos-devel@googlegroups.com as the
[development guide](https://github.com/sae-os/distribution/blob/main/docs/development.md)
describes, or open a pull request in this repository. For linked changes, test
the combined workspace and name the related series or pull requests.

The [MAINTAINERS](https://github.com/sae-os/distribution/blob/main/MAINTAINERS)
file of the distribution lists who looks after this repository.

## Licensing

See [AUTHORS](AUTHORS), [AGPL-3.0-only](LICENSE) and [file-level terms](REUSE.toml).
