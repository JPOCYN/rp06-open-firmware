# RP-06 Open Firmware

An independent open-source firmware project for the Littlebean 毛毛蟲點讀筆 Wi-Fi 2.0 (RP-06). The first milestone is a Rust core for offline book reading and a desktop simulator. A flashable RP-06 build is pending the board port.

## Try it

With stable Rust installed, clone the project and run:

```sh
cargo test --locked --all-features
cargo run --locked --features simulator --bin rp06-sim < examples/boot-and-read.txt
```

The simulator has two synthetic books. Tap code `100` or `200` to choose a book, then tap code `10` to request that book's audio. The same page code can belong to both books. The program prints playback requests and state changes. Pass `-- --silent` before the input redirection to suppress the ready tone.

## Reading and startup

The application core uses `no_std` Rust with zero heap allocation and no external dependencies. It accepts taps as soon as the sensor and the book catalog are ready. It then requests a single 80 ms tone as an optional cue. Book audio has priority over the cue. A decoder callback or elapsed time never controls readiness. Storage removal stops audio and clears the selected book.

The library accepts timestamp-independent events and returns at most one action per event. Board code reports readiness and handles optical decoding, catalog loading and audio playback. The [board port notes](docs/rp06-board.md) describe the adapter contract and the remaining work.

## Status

- Implemented and tested on a desktop host. Readiness, book selection, page lookup, startup tone requests, media removal and power cycling.
- RP-06 board work remaining. Build and boot on the target, identify and drive the optical sensor, mount the SD volume, drive the audio output and confirm recovery.
- Existing Littlebean book packs, USB storage, Wi-Fi, app pairing, recordings and updates are outside this milestone.

This source tree uses original code and synthetic examples. The [MIT license](LICENSE) covers the project files. Littlebean and its product names identify the intended hardware.
