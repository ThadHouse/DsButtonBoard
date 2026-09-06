use std::{
    env,
    error::Error,
    fs::{self, File},
    io::BufReader,
    path::Path,
    process::{Command, ExitCode, Stdio},
};

use cargo_metadata::Message;
use elf2uf2_core::{Family, elf2uf2};

fn main() -> ExitCode {
    match build_uf2() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn build_uf2() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let board = args
        .next()
        .ok_or("usage: cargo xtask <pico1|pico2> [cargo build options]")?;
    if board == "--help" || board == "-h" {
        println!("usage: cargo xtask <pico1|pico2> [cargo build options]");
        println!(
            "Build firmware and create a UF2 beside the ELF. Pass --release for a release build."
        );
        return Ok(());
    }
    let (package, target, family) = match board.to_str() {
        Some("pico1") => (
            "pico-controller-pico1",
            "thumbv6m-none-eabi",
            Family::RP2040,
        ),
        Some("pico2") => (
            "pico-controller-pico2",
            "thumbv8m.main-none-eabihf",
            Family::RP2350_ARM_S,
        ),
        _ => return Err(format!("unknown board {board:?}; expected pico1 or pico2").into()),
    };

    // build.rs runs before linking. This host task waits for Cargo to finish
    // before converting the executable reported by Cargo, including cached builds.
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("xtask must be inside the workspace")?;
    let mut child = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(workspace)
        .arg("build")
        .args(args)
        .args([
            "--package",
            package,
            "--target",
            target,
            "--message-format=json-render-diagnostics",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;
    let stdout = child.stdout.take().ok_or("could not read Cargo output")?;
    let mut executable = None;
    let mut message_error = None;
    for message in Message::parse_stream(BufReader::new(stdout)) {
        match message {
            Ok(Message::CompilerArtifact(artifact)) if artifact.target.name == package => {
                if let Some(path) = artifact.executable {
                    executable = Some(path);
                }
            }
            Ok(Message::TextLine(line)) => println!("{line}"),
            Err(error) => message_error = Some(error),
            _ => {}
        }
    }
    let status = child.wait()?;
    if !status.success() {
        return Err(format!("firmware build failed ({status})").into());
    }
    if let Some(error) = message_error {
        return Err(error.into());
    }
    let executable = executable.ok_or("Cargo did not report a firmware executable")?;
    let uf2_path = executable.with_extension("uf2");

    // Convert in memory so a conversion failure cannot leave a partial UF2.
    let mut uf2 = Vec::new();
    elf2uf2(BufReader::new(File::open(&executable)?), &mut uf2, family)?;
    fs::write(&uf2_path, uf2)?;
    println!("Created {uf2_path}");
    Ok(())
}
