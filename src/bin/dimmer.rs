use ::dimmer::*;
use anyhow::Result;
use clap::Parser;
use std::process::exit;

mod cli {
    include!("../cli.rs");
}

fn main() -> Result<()> {
    let args = cli::Args::parse();

    let state_file = args.state_file.unwrap_or_else(|| {
        let dirs = xdg::BaseDirectories::with_prefix("dim");
        dirs.place_config_file("stored_brightness")
            .expect("Failed to create xdg config path")
    });

    let dimmer: &mut dyn dimmer::Dimmer = match args.backend {
        cli::Dimmer::Sysfs => &mut crate::dimmer::Sysfs::<std::fs::File>::new()?,
        #[cfg(feature = "dbus")]
        cli::Dimmer::Dbus => &mut crate::dimmer::Dbus::new()?,
    };

    if args.save {
        dimmer.current()?.save(&state_file)?;
    }

    let target: Brightness = if args.restore {
        Brightness::from_file(state_file)?
    } else if let Some(target_str) = args.target_str {
        dimmer.parse_target(&target_str)?
    } else {
        let current = dimmer.current()?;
        let maximum = dimmer.maximum()?;
        let pct = (current / maximum) * 100.0;
        println!("Current brightness: {current} / {maximum} ({:.2}%)", pct);
        exit(0);
    };
    Ok(dimmer.transition(target, *args.duration, args.framerate)?)
}
