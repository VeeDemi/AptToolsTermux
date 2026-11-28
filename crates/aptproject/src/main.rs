use anyhow::{bail, Context, Result};
use apt::{AptFile, write::WriteOptions};
use std::{env, fs, path::Path};

fn usage() {
    eprintln!("aptproject export <input.apt> <project.json>");
    eprintln!("aptproject build <project.json> <output-base>");
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        usage();
        bail!("Invalid arguments");
    }

    match args[1].as_str() {
        "export" => {
            let input = Path::new(&args[2]);
            let output = Path::new(&args[3]);

            let file = AptFile::load(input)
                .with_context(|| format!("Loading {}", input.display()))?;

            let json = serde_json::to_string_pretty(&file)?;
            fs::write(output, json)?;

            println!("Exported editable APT project.");
            println!("Characters: {}", file.movie.characters.len());
            println!("Frames: {}", file.movie.frames.len());
            println!("Project: {}", output.display());
        }

        "build" => {
            let input = Path::new(&args[2]);
            let output = Path::new(&args[3]);

            let json = fs::read_to_string(input)?;
            let file: AptFile = serde_json::from_str(&json)
                .context("Invalid project JSON")?;

            let options = WriteOptions::from_header(&file.header);
            let (apt_data, const_data) = file.write(&options)?;

            let apt_path = output.with_extension("apt");
            let const_path = output.with_extension("const");

            fs::write(&apt_path, apt_data)?;
            fs::write(&const_path, const_data)?;

            println!("APT project rebuilt.");
            println!("{}", apt_path.display());
            println!("{}", const_path.display());
        }

        _ => {
            usage();
            bail!("Unknown command");
        }
    }

    Ok(())
}
