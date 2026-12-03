# Chronokeep Portal Quit

A small command line program that tells the [Chronokeep Portal](https://github.com/grecaun/chronokeep-portal)
running on the same computer to stop, or sends it a notification. The portal's systemd services use it to stop
portal cleanly, so no reads are lost when the service stops or the computer shuts down.

## Usage

```sh
chronokeep-portal-quit             # stop the portal
chronokeep-portal-quit hightemp    # send a high temperature notification (or h)
chronokeep-portal-quit maxtemp     # send a maximum temperature notification (or m)
```

Any other argument is rejected and nothing is sent, so a typo can't shut the portal down by mistake. The old UPS
arguments are no longer accepted.

## How it works

1. It sends `[DISCOVER_CHRONO_SERVER_REQUEST]` to the multicast address `224.0.44.88` on port `4488`, and waits up
   to 2 seconds for the portal's reply, which includes its control port.
2. It connects to that port on `127.0.0.1` and sends one JSON request: `{"command":"quit"}`, or
   `{"command":"set_noficiation","kind":"HIGH_TEMP"}` (or `MAX_TEMP`).
3. It prints the portal's reply and exits.

It only ever talks to a portal on the same computer.

## Installing

The portal's `install.sh` and `update.sh` download the latest release for the computer's architecture into
`/portal/` alongside portal itself, so it doesn't normally need installing by hand.

## Building

```sh
cargo build --release
cargo test
```

Releases are built by `.github/workflows/deploy.yml` when a tag is pushed. It runs `deploy.sh`, which installs
the cross compilers and builds for x86_64, aarch64 and armv7 Linux, then attaches a `.tar.gz` for each
(the executable and `quit-version.txt`) to the tag's release. `compile.sh` does the same for just the computer
it's run on.

## License

MIT. See [LICENSE](LICENSE).
