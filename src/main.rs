use std::error::Error;
use std::time::Duration;

use clap::Parser;
use tokio::time::{sleep, timeout};
use tokio_modbus::client::Context;
use tokio_modbus::prelude::*;

#[derive(Debug, Parser)]
#[command(
    name = "modbus_rtu_scan",
    about = "Scan Modbus RTU unit IDs with a register read request"
)]
struct Args {
    /// Serial port path, for example /dev/ttyUSB0 or COM3.
    #[arg(short = 'p', long)]
    port: String,

    /// Serial baud rate.
    #[arg(short = 'b', long, default_value_t = 9600)]
    baud: u32,

    /// Modbus function code: 3 reads holding registers, 4 reads input registers.
    #[arg(short = 'f', long, value_parser = clap::value_parser!(u8).range(3..=4))]
    function: u8,

    /// Starting register/address to read. Use raw Modbus addressing; 0 is the first address.
    #[arg(short = 'r', long)]
    register: u16,

    /// Number of registers to read.
    #[arg(short = 'l', long)]
    length: u16,

    /// First unit ID to scan.
    #[arg(short = 's', long, default_value_t = 1, value_parser = unit_id_parser)]
    start_id: u8,

    /// Last unit ID to scan.
    #[arg(short = 'e', long, default_value_t = 247, value_parser = unit_id_parser)]
    end_id: u8,

    /// Per-request timeout in milliseconds.
    #[arg(short = 't', long, default_value_t = 1000)]
    timeout_ms: u64,

    /// Delay between RTU requests in milliseconds.
    #[arg(short = 'd', long, default_value_t = 100)]
    delay_ms: u64,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    validate_args(&args)?;

    let builder = tokio_serial::new(&args.port, args.baud)
        .data_bits(tokio_serial::DataBits::Eight)
        .parity(tokio_serial::Parity::None)
        .stop_bits(tokio_serial::StopBits::One)
        .timeout(Duration::from_millis(args.timeout_ms));

    let serial = tokio_serial::SerialStream::open(&builder)?;
    let mut ctx = rtu::attach_slave(serial, Slave(args.start_id));
    let request_timeout = Duration::from_millis(args.timeout_ms);
    let request_delay = Duration::from_millis(args.delay_ms);

    for unit_id in args.start_id..=args.end_id {
        println!("Scanning unit ID: {unit_id}");
        ctx.set_slave(Slave(unit_id));

        let result = timeout(request_timeout, read_registers(&mut ctx, &args)).await;

        match result {
            Ok(Ok(Ok(registers))) => {
                println!("Unit {unit_id} responded: {registers:?}");
            }
            Ok(Ok(Err(exception))) => {
                println!("Unit {unit_id} Modbus exception: {exception:?}");
            }
            Ok(Err(err)) => {
                println!("Unit {unit_id} IO/protocol error: {err}");
            }
            Err(_) => {
                println!("Unit {unit_id} timeout");
            }
        }

        sleep(request_delay).await;
    }

    Ok(())
}

async fn read_registers(
    ctx: &mut Context,
    args: &Args,
) -> Result<Result<Vec<u16>, ExceptionCode>, tokio_modbus::Error> {
    match args.function {
        3 => ctx.read_holding_registers(args.register, args.length).await,
        4 => ctx.read_input_registers(args.register, args.length).await,
        _ => unreachable!("clap validates the function code range"),
    }
}

fn validate_args(args: &Args) -> Result<(), Box<dyn Error>> {
    if args.start_id > args.end_id {
        return Err(format!(
            "start ID ({}) must be less than or equal to end ID ({})",
            args.start_id, args.end_id
        )
        .into());
    }

    if args.length == 0 {
        return Err("length must be greater than 0".into());
    }

    if args.timeout_ms == 0 {
        return Err("timeout must be greater than 0 ms".into());
    }

    Ok(())
}

fn unit_id_parser(value: &str) -> Result<u8, String> {
    let unit_id = value
        .parse::<u8>()
        .map_err(|_| format!("'{value}' is not a valid unit ID"))?;

    if (1..=247).contains(&unit_id) {
        Ok(unit_id)
    } else {
        Err("unit ID must be in the range 1..=247".to_owned())
    }
}
