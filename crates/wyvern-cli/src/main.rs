use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use wyvern_core::ddp::{self, Level};
use wyvern_core::import::{ImportOptions, import_audio};
use wyvern_core::msf::Msf;
use wyvern_core::project::Project;
use wyvern_core::validate::{self, Severity};

#[derive(Parser)]
#[command(
    name = "wyvern",
    version,
    about = "Build, inspect and verify DDP 2.00 images"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a project from audio files, one track per file.
    New {
        project: PathBuf,
        #[arg(required = true)]
        audio: Vec<PathBuf>,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        performer: Option<String>,
        /// UPC-A or EAN-13 barcode.
        #[arg(long)]
        upc: Option<String>,
    },
    /// Check a project against Red Book rules.
    Validate { project: PathBuf },
    /// Render a project to a DDP 2.00 fileset; a multi-CD project gets one per CD, in
    /// folders named after OUT with " CD1", " CD2" and so on appended.
    Build {
        project: PathBuf,
        out: PathBuf,
        #[arg(long)]
        overwrite: bool,
    },
    /// Verify a DDP fileset: structure, PQ, CD-Text and checksums.
    Verify { ddp: PathBuf },
    /// Show the PQ listing and CD-Text of a DDP fileset.
    Info {
        ddp: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("wyvern-ddp")
}

const DEFAULT_MAX_FRAMES: u32 = (79 * 60 + 48) * 75;

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn print_issues(issues: &[validate::Issue]) -> bool {
    for i in issues {
        let label = match i.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        };
        println!("{label}: {}", i.message);
    }
    issues.iter().any(|i| i.severity == Severity::Error)
}

fn run(cli: Cli) -> Result<ExitCode> {
    match cli.command {
        Command::New {
            project,
            audio,
            title,
            performer,
            upc,
        } => {
            if project.exists() {
                bail!("{} already exists", project.display());
            }
            let mut p = Project::default();
            import_audio(
                &mut p,
                &audio,
                &ImportOptions::default(),
                &cache_dir(),
                &mut |i, f| {
                    eprint!("\rimporting {} ({:.0}%)   ", audio[i].display(), f * 100.0);
                    true
                },
            )?;
            eprintln!();
            p.album.text.title = title.unwrap_or_default();
            p.album.text.performer = performer.unwrap_or_default();
            p.album.upc = upc.unwrap_or_default();
            p.save(&project)?;
            println!("{} tracks, {}", p.tracks.len(), Msf::from_frames(p.end));
            Ok(ExitCode::SUCCESS)
        }
        Command::Validate { project } => {
            let p = load(&project)?;
            let failed = print_issues(&validate::project(&p, DEFAULT_MAX_FRAMES));
            Ok(if failed {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
        Command::Build {
            project,
            out,
            overwrite,
        } => {
            let p = load(&project)?;
            if print_issues(&validate::project(&p, DEFAULT_MAX_FRAMES)) {
                bail!("fix the errors above before building");
            }
            let opts = ddp::WriteOptions {
                overwrite,
                ..Default::default()
            };
            let discs = p.disc_count();
            for k in 0..discs {
                let dir = if discs == 1 {
                    out.clone()
                } else {
                    let mut name = out.file_name().unwrap_or_default().to_owned();
                    name.push(format!(" CD{}", k + 1));
                    out.with_file_name(name)
                };
                let mut shown = u32::MAX;
                let d = p.disc_project(k);
                let written = wyvern_core::export::write_ddp(&d, &dir, &opts, &mut |f| {
                    let pct = (f * 100.0) as u32;
                    if pct != shown {
                        shown = pct;
                        eprint!("\rwriting {}: {pct}%", dir.display());
                    }
                    true
                })?;
                eprintln!();
                for (name, size, md5) in &written.files {
                    println!("{md5}  {size:>12}  {name}");
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Verify { ddp } => {
            let (report, _) = ddp::verify(&ddp, &mut |_| {});
            for f in &report.findings {
                let label = match f.level {
                    Level::Ok => "ok",
                    Level::Warning => "warning",
                    Level::Error => "error",
                };
                println!("{label:>7}  {}", f.message);
            }
            Ok(if report.worst() == Level::Error {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
        Command::Info { ddp, json } => {
            info(&ddp, json)?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn load(path: &Path) -> Result<Project> {
    Project::load(path).with_context(|| format!("loading {}", path.display()))
}

fn info(dir: &Path, json: bool) -> Result<()> {
    let img = ddp::read(dir)?;
    let disc = img.disc()?;
    if json {
        let text = disc.cdtext.as_ref();
        let tracks: Vec<_> = disc
            .tracks
            .iter()
            .enumerate()
            .map(|(i, t)| {
                serde_json::json!({
                    "number": i + 1,
                    "pregap": t.pregap.map(|f| Msf::from_frames(f).to_string()),
                    "start": Msf::from_frames(t.start).to_string(),
                    "indexes": t.indexes.iter().map(|f| Msf::from_frames(*f).to_string()).collect::<Vec<_>>(),
                    "isrc": t.isrc,
                    "copy_permitted": t.copy_permitted,
                    "pre_emphasis": t.pre_emphasis,
                    "title": text.and_then(|c| c.tracks.get(i)).map(|f| f.title.clone()),
                    "performer": text.and_then(|c| c.tracks.get(i)).map(|f| f.performer.clone()),
                })
            })
            .collect();
        let v = serde_json::json!({
            "version": img.version(),
            "upc": disc.upc,
            "lead_out": Msf::from_frames(disc.lead_out).to_string(),
            "album_title": text.map(|c| c.album.title.clone()),
            "album_performer": text.map(|c| c.album.performer.clone()),
            "tracks": tracks,
        });
        println!("{}", serde_json::to_string_pretty(&v)?);
        return Ok(());
    }
    println!(
        "{}  UPC/EAN {}",
        img.version(),
        disc.upc.as_deref().unwrap_or("none")
    );
    if let Some(t) = &disc.cdtext {
        println!("{} / {}", t.album.performer, t.album.title);
    }
    println!("\nTrk Idx  Position  ISRC          Flags  Title");
    for (i, t) in disc.tracks.iter().enumerate() {
        let title = disc
            .cdtext
            .as_ref()
            .and_then(|c| c.tracks.get(i))
            .map(|f| f.title.as_str())
            .unwrap_or("");
        let flags = format!(
            "{}{}",
            if t.copy_permitted { "C" } else { "-" },
            if t.pre_emphasis { "E" } else { "-" }
        );
        if let Some(p) = t.pregap {
            println!("{:>3}  00  {}", i + 1, Msf::from_frames(p));
        }
        println!(
            "{:>3}  01  {}  {:<12}  {flags:<5}  {title}",
            i + 1,
            Msf::from_frames(t.start),
            t.isrc.as_deref().unwrap_or("")
        );
        for (k, x) in t.indexes.iter().enumerate() {
            println!("{:>3}  {:02}  {}", i + 1, k + 2, Msf::from_frames(*x));
        }
    }
    println!("Lead-out     {}", Msf::from_frames(disc.lead_out));
    Ok(())
}
