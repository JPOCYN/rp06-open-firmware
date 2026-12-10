use rp06_open_firmware::{Book, Catalog, ClipId, Event, Oid, Page, Reader, Settings, StartupSound};
use std::io::{self, BufRead};
use std::process::ExitCode;

const BOOKS: &[Book<'static>] = &[
    Book {
        cover: Oid(100),
        pages: &[Page {
            oid: Oid(10),
            clip: ClipId(1001),
        }],
    },
    Book {
        cover: Oid(200),
        pages: &[Page {
            oid: Oid(10),
            clip: ClipId(2001),
        }],
    },
];

fn parse_event(text: &str) -> Result<Event, &'static str> {
    match text {
        "on" => Ok(Event::PowerOn),
        "off" => Ok(Event::PowerOff),
        "sensor-ready" => Ok(Event::SensorReady),
        "sensor-lost" => Ok(Event::SensorLost),
        "storage-ready" => Ok(Event::StorageReady),
        "storage-lost" => Ok(Event::StorageLost),
        _ => {
            let number = text.strip_prefix("tap ").ok_or("unknown event")?;
            let oid = number
                .parse()
                .map_err(|_| "expected a numeric optical code")?;
            Ok(Event::Tap(Oid(oid)))
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let startup_sound = match args.as_slice() {
        [] => StartupSound::Beep,
        [flag] if flag == "--silent" => StartupSound::Silent,
        _ => return Err("usage: rp06-sim [--silent]".into()),
    };
    let settings = Settings { startup_sound };
    let mut reader = Reader::new(Catalog::new(BOOKS).expect("valid demo books"), settings);
    for (index, line) in io::stdin().lock().lines().enumerate() {
        let line = line.map_err(|err| err.to_string())?;
        let input = line.split('#').next().unwrap_or_default().trim();
        if input.is_empty() {
            continue;
        }
        let event = parse_event(input).map_err(|err| format!("line {}: {err}", index + 1))?;
        let action = reader.handle(event);
        println!("{event:?} -> {:?} {action:?}", reader.state());
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
