# modbus_rtu_scan

A small command-line tool for scanning Modbus RTU unit IDs (slave addresses) on a
serial bus. It walks a range of unit IDs, sends a register-read request to each one,
and reports whether the device responded, returned a Modbus exception, raised an
I/O error, or timed out. Useful for discovering devices on an RS-485 line when you
don't know their configured addresses.

## Features

- Scans a configurable range of unit IDs (1–247).
- Reads holding registers (function code 3) or input registers (function code 4).
- Configurable serial port, baud rate, timeout, and inter-request delay.
- Clear per-unit output: response data, Modbus exception, I/O/protocol error, or timeout.
- Fixed 8-N-1 serial framing (8 data bits, no parity, 1 stop bit).

## Installation

Requires a [Rust toolchain](https://www.rust-lang.org/tools/install) (edition 2024).

```bash
git clone https://github.com/JavaChiips/modbus_rtu_scan.git
cd modbus_rtu_scan
cargo build --release
```

The compiled binary is at `target/release/modbus_rtu_scan`.

## Usage

```bash
modbus_rtu_scan --port <PORT> --function <3|4> --register <ADDR> --length <N> [options]
```

### Options

| Flag | Long | Default | Description |
|------|------|---------|-------------|
| `-p` | `--port` | *(required)* | Serial port path, e.g. `/dev/ttyUSB0` or `COM3`. |
| `-b` | `--baud` | `9600` | Serial baud rate. |
| `-f` | `--function` | *(required)* | Function code: `3` = read holding registers, `4` = read input registers. |
| `-r` | `--register` | *(required)* | Starting register/address (raw Modbus addressing; `0` is the first address). |
| `-l` | `--length` | *(required)* | Number of registers to read (must be > 0). |
| `-s` | `--start-id` | `1` | First unit ID to scan (1–247). |
| `-e` | `--end-id` | `247` | Last unit ID to scan (1–247). |
| `-t` | `--timeout-ms` | `1000` | Per-request timeout in milliseconds. |
| `-d` | `--delay-ms` | `100` | Delay between requests in milliseconds. |

### Examples

Scan all unit IDs on `/dev/ttyUSB0`, reading one holding register at address 0:

```bash
modbus_rtu_scan -p /dev/ttyUSB0 -f 3 -r 0 -l 1
```

Scan unit IDs 1–20 at 19200 baud, reading two input registers starting at address 100,
with a 500 ms timeout:

```bash
modbus_rtu_scan -p /dev/ttyUSB0 -b 19200 -f 4 -r 100 -l 2 -s 1 -e 20 -t 500
```

### Sample output

```
Scanning unit ID: 1
Unit 1 responded: [4321]
Scanning unit ID: 2
Unit 2 timeout
Scanning unit ID: 3
Unit 3 Modbus exception: IllegalDataAddress
```

## Notes

- Uses raw Modbus register addressing. A "40001" convention holding register maps to
  raw address `0`; adjust `--register` accordingly for your device's documentation.
- The scan is sequential and single-threaded; total run time is roughly
  `(end_id - start_id + 1) x (delay_ms + response_time)`.

## Built with

- [`clap`](https://crates.io/crates/clap) — command-line argument parsing
- [`tokio`](https://crates.io/crates/tokio) — async runtime
- [`tokio-modbus`](https://crates.io/crates/tokio-modbus) — Modbus RTU client
- [`tokio-serial`](https://crates.io/crates/tokio-serial) — serial port access

## License

No license has been specified for this project.
