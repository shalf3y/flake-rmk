# Lever Flake RMK Firmware

[RMK](https://rmk.rs) firmware for the [Lever Flake](https://github.com/lever-tech/flake) split keyboard. The keymap is the same as in the [ZMK firmware](https://github.com/lever-tech/flake-firmware).

<img alt="keymap" width="100%" src="https://raw.githubusercontent.com/lever-tech/flake-firmware/main/docs/keymap.svg">

## Why RMK

- **Change keys without flashing.** Edit keys, layers, combos and macros in [Vial](https://get.vial.today). Changes work right away.
- **One simple config.** The pins, the keymap and the battery settings are all in [`keyboard.toml`](./keyboard.toml).
- **Fast.** RMK reports about 2 ms latency over USB and 10 ms over Bluetooth.
- **Modern code.** RMK is written in Rust, which helps to prevent many memory bugs.

ZMK is older, has a bigger community and supports soft off. If you need that, stay with the [original firmware](https://github.com/lever-tech/flake-firmware).

> [!WARNING]
> **RMK has no soft off.** The soft off key from the ZMK keymap does nothing here. The keyboard goes to a light sleep after 15 minutes, but any key press wakes it up, and it still uses a little battery. For travel or long storage, disconnect the battery.

## Flash

> [!WARNING]
> After you flash RMK, the normal ZMK firmware will no longer start. You can still go back, see [Return to ZMK](#return-to-zmk).

1. Download `lever_flake_left.uf2` and `lever_flake_right.uf2` from the [latest release](https://github.com/shalf3y/flake-rmk/releases/latest).
2. Connect the left half over USB and quickly press reset twice. A USB drive appears.
3. Copy `lever_flake_left.uf2` to the drive.
4. Do the same for the right half with `lever_flake_right.uf2`.

If you used the keyboard over Bluetooth before, remove it from your device and pair it again.

## Change the keymap

Connect the left half over USB and open [Vial](https://get.vial.today). To unlock it, hold the inner thumb key on the right half and the lowest key of the inner column on the left half.

You can also edit [`keyboard.toml`](./keyboard.toml) and push. GitHub builds the new firmware for you. To get it, open the **Actions** tab, pick the latest green run and download `lever_flake_rmk`.

## Build on your computer

You need [rustup](https://rustup.rs), Clang and `arm-none-eabi-gcc`.

```shell
cargo install cargo-make flip-link
cargo make uf2
```

The files appear in `dist/`.

## Return to ZMK

Add the `nrf52840-nosd` snippet to both halves in `build.yaml` of the ZMK firmware, then build and flash it:

```yaml
- board: xiao_ble//zmk
  shield: lever_flake_left
  snippet: studio-rpc-usb-uart nrf52840-nosd
- board: xiao_ble//zmk
  shield: lever_flake_right
  snippet: nrf52840-nosd
```

## Links

- [Lever Flake keyboard](https://github.com/lever-tech/flake): design files and build guide
- [Lever Flake ZMK firmware](https://github.com/lever-tech/flake-firmware): the original firmware
- [RMK](https://github.com/rmk-rs/rmk): the firmware framework used here

## Thanks

Big thanks to [axseem](https://github.com/axseem), who created the Flake keyboard and its original firmware. The keymap and the pin layout in this repo come from that work.

## License

Same as RMK: [MIT](./LICENSE-MIT) or [Apache 2.0](./LICENSE-APACHE), whichever you prefer.
