use anyhow::{anyhow, Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use std::fs;
use std::path::{Path, PathBuf};

mod plot;
mod stats;

#[derive(Parser, Debug)]
#[command(name = "rustennis", version, about = "ATP stats + BI-style plots (Rust)")]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Produce top stats (wins, losses, winrate) from ATP matches CSVs
    Stats {
        /// Path to matches CSV (atp_matches_2023.csv) OR folder (data/tennis_atp_data)
        #[arg(long)]
        matches: PathBuf,

        /// Top N to show
        #[arg(long, default_value_t = 10)]
        top: usize,

        /// Minimum matches (wins + losses) to be included
        #[arg(long, default_value_t = 0)]
        min_matches: u32,

        /// Output directory
        #[arg(long, default_value = "out")]
        out_dir: PathBuf,

        /// Output format
        #[arg(long, value_enum, default_value_t = OutFormat::Both)]
        format: OutFormat,
    },
}

#[derive(Copy, Clone, Debug, ValueEnum)]
enum OutFormat {
    Csv,
    Png,
    Both,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.cmd {
        Commands::Stats {
            matches,
            top,
            min_matches,
            out_dir,
            format,
        } => run_stats(&matches, top, min_matches, &out_dir, format),
    }
}

fn run_stats(matches: &Path, top: usize, min_matches: u32, out_dir: &Path, format: OutFormat) -> Result<()> {
    fs::create_dir_all(out_dir).context("failed to create out-dir")?;

    // Accepts file or folder.
    let input = fs::canonicalize(matches).unwrap_or_else(|_| matches.to_path_buf());
    if !input.exists() {
        return Err(anyhow!("matches path not found: {}", matches.display()));
    }

    // If folder: load only atp_matches_1968..2023.csv
    // If file: load that file
    let files = if input.is_dir() {
        stats::discover_year_csvs(&input, 1968, 2023)?
    } else {
        vec![input.clone()]
    };

    if files.is_empty() {
        return Err(anyhow!(
            "no match CSVs found. If passing a folder, expected files like atp_matches_1968.csv..atp_matches_2023.csv inside {}",
            input.display()
        ));
    }

    let computed = stats::compute_from_many_csvs(&files)
        .with_context(|| format!("failed computing stats from {} input file(s)", files.len()))?;

    stats::print_tables(&computed, top, min_matches);

    // Write outputs depending on format
    match format {
        OutFormat::Csv => {
            stats::write_csvs(&computed, &out_dir.to_path_buf(), top, min_matches)?;
        }
        OutFormat::Png => {
            let out_png_wins = out_dir.join("top_wins.png");
            let out_png_losses = out_dir.join("top_losses.png");
            let out_png_wr = out_dir.join("top_winrate.png");

            plot::write_all_plots(
                &computed,
                top,
                min_matches,
                &out_png_wins,
                &out_png_losses,
                &out_png_wr,
            )?;
        }
        OutFormat::Both => {
            stats::write_csvs(&computed, &out_dir.to_path_buf(), top, min_matches)?;

            let out_png_wins = out_dir.join("top_wins.png");
            let out_png_losses = out_dir.join("top_losses.png");
            let out_png_wr = out_dir.join("top_winrate.png");

            plot::write_all_plots(
                &computed,
                top,
                min_matches,
                &out_png_wins,
                &out_png_losses,
                &out_png_wr,
            )?;
        }
    }

    // Log final
    println!("\nOK");
    if input.is_dir() {
        println!("Matches: {} (folder aggregated: {} files)", input.display(), files.len());
    } else {
        println!("Matches: {}", input.display());
    }
    println!("Out dir: {}", out_dir.display());
    println!("Format:  {:?}", format);
    println!("Files (when generated):");
    println!("  - top_wins.csv / top_wins.png");
    println!("  - top_losses.csv / top_losses.png");
    println!("  - top_winrate.csv / top_winrate.png");

    Ok(())
}
