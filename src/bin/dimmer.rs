use ::dimmer::*;
use anyhow::Result;
use clap::Parser;
use std::fs::File;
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
        cli::Dimmer::Sysfs => {
            let f = File::create(&Brightness::find_file("brightness")?)?;
            &mut crate::dimmer::Sysfs::with_file(f)
        }
        cli::Dimmer::Dbus => &mut crate::dimmer::Dbus::new()?,
    };

    let duration: f32 = args.duration.as_secs_f32();

    let current = Brightness::current()?;
    let maximum = Brightness::max()?;

    if args.save {
        current.save(&state_file)?;
    }

    let target: Brightness = if args.restore {
        Brightness::from_file(state_file)?
    } else if let Some(target_str) = args.target_str {
        Brightness::parse(&target_str, current, maximum)?
    } else {
        let pct = (current / maximum) * 100.0;
        println!("Current brightness: {current} / {maximum} ({:.2}%)", pct);
        exit(0);
    };
    let target = if target > maximum { maximum } else { target };

    let total_frames = (duration * args.framerate as f32).floor() as u32;

    let (step_size, dimming): (u32, bool) = match (*target, *current) {
        (t, o) if t > o => ((t - o) / total_frames, false),
        (t, o) if o > t => ((o - t) / total_frames, true),
        (_t, _o) => exit(0),
    };

    let mut brightness = current;
    for _i in 0..total_frames {
        if dimming {
            if *brightness < step_size {
                brightness = Brightness::new(0);
            } else {
                brightness = brightness - step_size;
            }
        } else if *(target - *brightness) < step_size {
            brightness = target;
        } else {
            brightness = brightness + step_size;
        }

        dimmer.set(brightness)?;
        std::thread::sleep(std::time::Duration::from_millis(1000 / 60));
    }
    Ok(())
}
