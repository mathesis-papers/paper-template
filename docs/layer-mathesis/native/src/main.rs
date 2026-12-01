use clap::{Parser, Subcommand};
use mathesis_layer::{
    harness, history,
    layout::{self, Layer},
    migration, paper, requests, site,
    util::*,
};
use serde_json::json as value;
use std::{fs, path::PathBuf};
#[derive(Parser)]
#[command(
    name = "mathesis",
    version,
    about = "Native Mathesis paper adapter; tbook remains the external book engine"
)]
struct Cli {
    #[arg(long, global = true)]
    root: Option<PathBuf>,
    #[arg(long, global = true, hide = true)]
    layer_assets: Option<PathBuf>,
    #[command(subcommand)]
    command: Commands,
}
#[derive(Subcommand)]
enum Commands {
    /// Install exact core workflows, pinned environment and engineering tools.
    HarnessSetup {
        #[arg(long)]
        repository: String,
        #[arg(long, default_value = "main")]
        branch: String,
        #[arg(long, default_value = "mathlib")]
        profile: String,
        #[arg(long)]
        checker_source: Option<PathBuf>,
        /// Reuse a caller-built tool from the exact clean checker source.
        #[arg(long, requires = "checker_source")]
        checker_binary: Option<PathBuf>,
        #[arg(long)]
        auto_merge: bool,
    },
    /// Delegate a paper command to the pinned core; does not grant admission.
    #[command(trailing_var_arg = true)]
    Harness {
        #[arg(long)]
        checker_source: Option<PathBuf>,
        /// Reuse a caller-built tool from the exact clean checker source.
        #[arg(long, requires = "checker_source")]
        checker_binary: Option<PathBuf>,
        #[arg(required = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    Fill {
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        slug: String,
        #[arg(long)]
        title_zh: String,
        #[arg(long)]
        title_en: String,
        #[arg(long)]
        repository: String,
        #[arg(long)]
        short_slug_reason: Option<String>,
    },
    Check {
        #[arg(long)]
        complete: bool,
        #[arg(long)]
        layout_only: bool,
    },
    Front,
    Tidy {
        #[arg(long, required_unless_present = "apply", conflicts_with = "apply")]
        dry_run: bool,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        archive: Option<PathBuf>,
    },
    Zenodo {
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        tag: String,
    },
    Site {
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        strict: bool,
    },
    History {
        #[arg(long)]
        work: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    Requests {
        #[arg(long)]
        mapping: Option<PathBuf>,
    },
    Migrate {
        #[arg(long)]
        version: String,
        #[arg(long)]
        notes_output: Option<PathBuf>,
    },
    #[command(trailing_var_arg = true)]
    UpdateLayer {
        #[arg(allow_hyphen_values = true)]
        args: Vec<String>,
    },
    RuntimeIdentity,
}
fn execute(cli: Cli) -> Result<()> {
    if matches!(cli.command, Commands::RuntimeIdentity) {
        println!("{}", env!("MATHESIS_LAYER_SOURCE_ID"));
        return Ok(());
    }
    let site_mode = matches!(cli.command, Commands::Site { .. });
    let root = cli
        .root
        .unwrap_or_else(|| {
            if site_mode {
                PathBuf::from(".")
            } else {
                std::env::var_os("MATHESIS_LAYER_DEFAULT_ROOT")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("."))
            }
        })
        .canonicalize()?;
    let assets = cli
        .layer_assets
        .or_else(|| std::env::var_os("MATHESIS_LAYER_ASSETS").map(PathBuf::from))
        .unwrap_or_else(|| root.join("docs/layer-mathesis"));
    let layer = Layer::new(assets)?;
    match cli.command {
        Commands::HarnessSetup {
            repository,
            branch,
            profile,
            checker_source,
            checker_binary,
            auto_merge,
        } => {
            let result = harness::setup(
                &layer,
                &root,
                checker_source.as_deref(),
                checker_binary.as_deref(),
                &repository,
                &branch,
                &profile,
                auto_merge,
            )?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        Commands::Harness {
            checker_source,
            checker_binary,
            args,
        } => {
            require(
                args.first().is_some_and(|a| a.starts_with("paper-")),
                "use the core paper commands",
            )?;
            let checker = harness::binary(
                &layer,
                &root,
                checker_source.as_deref(),
                checker_binary.as_deref(),
            )?;
            let output = run(std::process::Command::new(checker)
                .args(args)
                .current_dir(&root))?;
            print!("{}", String::from_utf8_lossy(&output.stdout));
            eprint!("{}", String::from_utf8_lossy(&output.stderr));
        }
        Commands::Fill {
            input,
            slug,
            title_zh,
            title_en,
            repository,
            short_slug_reason,
        } => paper::fill(
            &layer,
            &root,
            paper::Fill {
                source: &input.canonicalize()?,
                slug: &slug,
                title_zh: &title_zh,
                title_en: &title_en,
                repository: &repository,
                short_slug_reason: short_slug_reason.as_deref(),
            },
        )?,
        Commands::Check {
            complete,
            layout_only,
        } => {
            if layout_only {
                require(!complete, "--layout-only and --complete cannot be combined")?;
                layout::check(&layer, &root)?;
            } else {
                paper::check(&layer, &root, complete)?;
            }
        }
        Commands::Front => paper::front(&root)?,
        Commands::Tidy { apply, archive, .. } => {
            layout::tidy(&layer, &root, apply, archive.as_deref())?;
        }
        Commands::Zenodo { output, tag } => {
            let output = if output.is_absolute() {
                output
            } else {
                root.join(output)
            };
            paper::zenodo(&layer, &root, &output, &tag)?;
        }
        Commands::Site { out, strict } => {
            let out = out
                .or_else(|| std::env::var_os("TBOOK_SITE_OUT").map(PathBuf::from))
                .ok_or_else(|| {
                    invalid("site requires --out or the external TBOOK_SITE_OUT hook variable")
                })?;
            let out = if out.is_absolute() {
                out
            } else {
                root.join(out)
            };
            if strict {
                site::emit(&root, &out)?;
            } else {
                site::post_build(&root, &out)?;
            }
        }
        Commands::History { work, out } => {
            let hashes = if let Some(out) = out {
                let out = if out.is_absolute() {
                    out
                } else {
                    root.join(out)
                };
                fs::create_dir_all(&out)?;
                history::emit(&root, &out, &work)?
            } else {
                history::files(&root, &work)?
            };
            println!("{}", serde_json::to_string_pretty(&sorted(&hashes))?);
        }
        Commands::Requests { mapping } => {
            let path = mapping.unwrap_or_else(|| root.join(".mathesis/book.json"));
            let path = if path.is_absolute() {
                path
            } else {
                root.join(path)
            };
            let mapping = json(&path)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&value!(requests::result_requests(&mapping)?))?
            );
        }
        Commands::Migrate {
            version,
            notes_output,
        } => {
            if let Some(path) = &notes_output {
                require(!present(path), "migration notes output already exists")?;
            }
            let notes = migration::migrate(&layer, &root, &version)?;
            if let Some(path) = notes_output {
                write_json(&path, &value!(notes))?;
            } else {
                println!("{}", serde_json::to_string(&notes)?);
            }
        }
        Commands::UpdateLayer { args } => migration::update(&layer, &root, &args)?,
        Commands::RuntimeIdentity => unreachable!(),
    }
    Ok(())
}
fn main() {
    if let Err(e) = execute(Cli::parse()) {
        eprintln!("Mathesis: {e}");
        std::process::exit(1)
    }
}
