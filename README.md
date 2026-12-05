# Webcam Control

A native GTK4 application for adjusting Linux V4L2 webcam controls. It discovers
video devices and displays supported integer, boolean, and menu controls using
the camera's own metadata. Changes are applied immediately; nothing is written
when the app loads. Refresh devices after connecting a camera.

Some cameras expose several `/dev/video*` nodes; select the one with controls.
Unsupported control types (including integer menus, buttons, strings and compound
controls) are not shown. Inactive, read-only, or unavailable controls cannot be
edited. Automatic modes may make manual controls inactive; the app reloads
controls after each change.

## Run

Install Rust 1.100.0, GTK4 development libraries, pkg-config, clang/libclang,
and Linux V4L2 headers. Then run:

```sh
cargo run --locked
```

The user must have permission to open the chosen `/dev/video*` node for reading
and writing. Desktop session device permissions are typically managed by udev
and logind; consult your distribution's documentation if access is denied.
The application does not persist settings across camera reconnects or reboots.

## Validate

With Docker or Podman installed, run:

```sh
./scripts/validate.sh
```

Set `CONTAINER_ENGINE=docker` or `CONTAINER_ENGINE=podman` to choose an engine.
The script builds `containers/validation.Dockerfile`, mounts the source read-only,
and runs formatting, Clippy, a build, unit tests and GTK GUI tests under Xvfb on a copy.
It does not pass webcam devices into the container. Dependency downloads and
container image builds require network access. Cargo downloads and build
artifacts are cached in a container volume scoped to the checkout and validation
image; the first run is still a full build. The script prints the volume name.
To discard the cache, remove that volume with the selected engine, for example
`podman volume rm <volume-name>` (or `docker volume rm <volume-name>`).
Old image versions can leave unused cache volumes behind. The same script can be
invoked in any CI environment with a working container engine.

For local development with the dependencies above and Xvfb installed:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked
GDK_BACKEND=x11 xvfb-run -a cargo test --locked -- --test-threads=1
```

Optional manual hardware check: run the application, select a camera, and
inspect the displayed controls. Only change a setting when you intend to change
your camera; restore it manually afterwards.

## Design and contributions

`src/camera.rs` encapsulates V4L2 discovery, control metadata and writes behind
a backend interface. `src/ui.rs` builds the GTK interface and tests it with a
mock backend. Tests never need a camera. The project uses Rust edition 2024,
gtk4-rs 0.11.5 and v4l 0.14.0; dependencies are pinned in `Cargo.lock`.

Agents and contributors should follow `AGENTS.md` and use the
**Plan → Build → Validate → Commit** workflow: start from an up-to-date
`feature/<work-description>` branch from `main`, obtain plan approval before
implementation, keep changes and commits focused, keep documentation current,
run the validation harness, and finish with a concise review summary asking for
review and merge into `main`. Do not test setting changes against real hardware
without permission.
