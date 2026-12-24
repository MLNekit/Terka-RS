//! Rewrites the saved time of day of a world file.
use std::process::ExitCode;
use terraria_saves::world::WorldFile;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 5 {
        eprintln!("usage: world_time <in.wld> <out.wld> <ticks> <day|night>");
        return ExitCode::FAILURE;
    }
    let Ok(bytes) = std::fs::read(&args[1]) else {
        return ExitCode::FAILURE;
    };
    let Ok(mut world) = WorldFile::parse(&bytes) else {
        return ExitCode::FAILURE;
    };
    let Ok(ticks) = args[3].parse::<f64>() else {
        return ExitCode::FAILURE;
    };
    let day = match args[4].as_str() {
        "day" => true,
        "night" => false,
        _ => return ExitCode::FAILURE,
    };
    if !world.set_time(ticks, day) {
        return ExitCode::FAILURE;
    }
    let Ok(out) = world.to_bytes() else {
        return ExitCode::FAILURE;
    };
    match std::fs::write(&args[2], out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
