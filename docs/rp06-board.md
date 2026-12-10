# Porting to the RP-06

The reviewed RP-06 261109.03 program disassembles as pi32v2. The package identifies the AC7911 family, which corresponds to JieLi's WL82 platform. Confirm the SoC marking and PCB revision before borrowing assumptions from another product with the same CPU. The public pi32v2 Rust fork has demonstrated `no_std` builds on a different AC791N device. Its toolchain and board examples are starting points for this port. [JieLi SDK build guide](https://doc.zh-jieli.com/AC79/zh-cn/master/getting_started/project_download/download.html) · [pi32v2 Rust port](https://github.com/jvitkauskas/pi32v2-rust) · [pi32v2 instruction set and board examples](https://github.com/jvitkauskas/pi32v2-isa)

## Connect the board to the reader

Dispatch `Reader::handle` from one serialized task. Have drivers post events from their own tasks or interrupt handlers. Start optical and SD initialization independently where the board permits.

| Adapter | Contract |
| --- | --- |
| Power | Deliver `PowerOn` before starting the drivers. Deliver `PowerOff` and stop audio before powering down. Ignore stale device events from an earlier boot. |
| Optical sensor | Report `SensorReady` once initialization has succeeded. Send `Tap` for a decoded code using the sensor's repeat filter. Report `SensorLost` before reinitializing. |
| Storage | Build a sorted immutable catalog. Publish it with `Reader::replace_catalog` as needed. Report `StorageReady` when the index and clip files are usable, and `StorageLost` before unmounting or switching the disk to USB. Keep the borrowed catalog alive while the reader uses it. |
| Audio | Schedule `PlayReadyTone` on an idle output. Give `PlayClip` priority and allow it to interrupt the tone. `SelectBook` stops the previous book's audio. Handle `StopAudio` promptly. Keep playback callbacks out of the reader's readiness state. |

## Board bring-up

1. Cross-build a minimal `no_std` program with the pi32v2 fork. Confirm the RP-06 memory map, UART pins and a reversible way to launch a test image. Verify serial output on a spare unit before writing a bootable image.
2. Confirm the optical module and GPIO mapping on the RP-06 board. The stock application passes GPIO identifiers `0x79` and `0x77` together during sensor setup. Verify pin routing, active levels, voltage and timing in hardware. Capture a known good cover and page tap to test decoding.
3. Mount the SD card read-only and build a catalog from an original fixture. Identify both codec and amplifier enables, verify audio output, and test a page tap immediately after both readiness events.
4. Measure time from power-on to sensor ready, storage ready and first decoded tap. A stock-derived experiment reached roughly 2–3 seconds on one unit after skipping the original greeting. That result belongs to the stock-derived image. The new board port has no hardware timing measurements yet.
5. Validate rollback, the RP-06 image layout and power-loss recovery before distributing a flashable build. Existing book-pack support also needs a documented format and independently created fixtures.

Keep board measurements reproducible by noting the hardware revision and the firmware build used. Use original or redistributable assets in tests.
