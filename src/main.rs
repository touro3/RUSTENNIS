// src/main.rs
use anyhow::{anyhow, Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

mod plot;
mod stats;

#[derive(Parser, Debug)]
#[command(name = "rustennis", version, about = "ATP stats + plots (CSV + Plotters)")]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Produce top stats (wins, losses, winrate) from ATP matches CSV
    Stats {
        /// Path to matches CSV (atp_matches_2023.csv etc)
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
        #[arg(long, default_value_t = OutFormat::Both)]
        format: OutFormat,

        /// Print tables to stdout
        #[arg(long, default_value_t = true)]
        print: bool,
    },
}

#[derive(Copy, Clone, Debug, ValueEnum)]
enum OutFormat {
    Csv,
    Png,
    Both,
}

impl fmt::Display for OutFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            OutFormat::Csv => "csv",
            OutFormat::Png => "png",
            OutFormat::Both => "both",
        };
        write!(f, "{s}")
    }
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
            print,
        } => run_stats(matches, top, min_matches, out_dir, format, print)?,
    }

    Ok(())
}

fn run_stats(
    matches: PathBuf,
    top: usize,
    min_matches: u32,
    out_dir: PathBuf,
    format: OutFormat,
    print: bool,
) -> Result<()> {
    let matches_path = resolve_matches_path(&matches)?;
    fs::create_dir_all(&out_dir).context("failed to create out-dir")?;

    let computed = stats::compute_from_csv(&matches_path)?;

    if print {
        stats::print_tables(&computed, top, min_matches);
    }

    match format {
        OutFormat::Csv => {
            stats::write_csvs(&computed, &out_dir, top, min_matches)?;
        }
        OutFormat::Png => {
            write_plots(&computed, &out_dir, top, min_matches)?;
        }
        OutFormat::Both => {
            stats::write_csvs(&computed, &out_dir, top, min_matches)?;
            write_plots(&computed, &out_dir, top, min_matches)?;
        }
    }

    println!("\nOK");
    println!("Matches: {}", matches_path.display());
    println!("Out dir: {}", out_dir.display());
    println!("Format:  {}", format);
    println!("Files (when generated):");
    println!("  - top_wins.csv / top_wins.png");
    println!("  - top_losses.csv / top_losses.png");
    println!("  - top_winrate.csv / top_winrate.png");

    Ok(())
}

/// Resolve paths like:
/// - user passes data/atp_matches_2023.csv (wrong)
/// - real location is data/tennis_atp_data/atp_matches_2023.csv
fn resolve_matches_path(p: &Path) -> Result<PathBuf> {
    if p.exists() {
        return Ok(fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()));
    }

    if let Some(fname) = p.file_name() {
        let hint = PathBuf::from("data/tennis_atp_data").join(fname);
        if hint.exists() {
            return Ok(fs::canonicalize(&hint).unwrap_or(hint));
        }
    }

    Err(anyhow!(
        "matches CSV not found: {} (also tried data/tennis_atp_data/<filename>)",
        p.display()
    ))
}

fn write_plots(
    c: &stats::Computed,
    out_dir: &Path,
    top: usize,
    min_matches: u32,
) -> Result<()> {
    let wins = c.top_wins(top);
    let losses = c.top_losses(top);
    let winrate = c.top_winrate(top, min_matches);

    let out_png_wins = out_dir.join("top_wins.png");
    let out_png_losses = out_dir.join("top_losses.png");
    let out_png_wr = out_dir.join("top_winrate.png");

    {
        let categories: Vec<String> = wins.iter().map(|(p, _)| p.clone()).collect();
        let values: Vec<i64> = wins.iter().map(|(_, v)| *v).collect();
        plot::barh_i64(
            &out_png_wins,
            &format!("Top {top} Wins (min matches: {min_matches})"),
            "Wins",
            &categories,
            &values,
        )?;
    }

    {
        let categories: Vec<String> = losses.iter().map(|(p, _)| p.clone()).collect();
        let values: Vec<i64> = losses.iter().map(|(_, v)| *v).collect();
        plot::barh_i64(
            &out_png_losses,
            &format!("Top {top} Losses (min matches: {min_matches})"),
            "Losses",
            &categories,
            &values,
        )?;
    }

    {
        let categories: Vec<String> = winrate.iter().map(|(p, _)| p.clone()).collect();
        let values: Vec<f64> = winrate.iter().map(|(_, v)| *v).collect();
        plot::barh_f64_percent(
            &out_png_wr,
            &format!("Top {top} Win Rate (min matches: {min_matches})"),
            "Win rate",
            &categories,
            &values,
        )?;
    }

    Ok(())
}
