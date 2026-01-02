use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use tabled::{Table, Tabled};

#[derive(Debug, Deserialize)]
struct MatchRow {
    #[serde(default)]
    winner_name: String,
    #[serde(default)]
    loser_name: String,
}

#[derive(Debug, Default)]
pub struct Computed {
    pub wins: HashMap<String, u32>,
    pub losses: HashMap<String, u32>,
}

impl Computed {
    pub fn total_matches(&self, player: &str) -> u32 {
        self.wins.get(player).copied().unwrap_or(0) + self.losses.get(player).copied().unwrap_or(0)
    }

    pub fn winrate(&self, player: &str) -> Option<f64> {
        let w = self.wins.get(player).copied().unwrap_or(0) as f64;
        let l = self.losses.get(player).copied().unwrap_or(0) as f64;
        let t = w + l;
        if t <= 0.0 {
            None
        } else {
            Some(w / t)
        }
    }

    pub fn top_wins(&self, n: usize) -> Vec<(String, i64)> {
        top_n_map(&self.wins, n)
    }

    pub fn top_losses(&self, n: usize) -> Vec<(String, i64)> {
        top_n_map(&self.losses, n)
    }

    pub fn top_winrate(&self, n: usize, min_matches: u32) -> Vec<(String, f64)> {
        let mut players: HashSet<&String> = HashSet::new();
        for k in self.wins.keys() {
            players.insert(k);
        }
        for k in self.losses.keys() {
            players.insert(k);
        }

        let mut v: Vec<(String, f64)> = players
            .into_iter()
            .filter_map(|p| {
                let total = self.total_matches(p);
                if total < min_matches {
                    return None;
                }
                self.winrate(p).map(|wr| (p.to_string(), wr))
            })
            .collect();

        v.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        v.truncate(n);
        v
    }
}

pub fn discover_year_csvs(dir: &Path, start_year: i32, end_year: i32) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for year in start_year..=end_year {
        let fname = format!("atp_matches_{year}.csv");
        let p = dir.join(fname);
        if p.exists() {
            out.push(fs::canonicalize(&p).unwrap_or(p));
        }
    }
    Ok(out)
}

pub fn compute_from_many_csvs(files: &[PathBuf]) -> Result<Computed> {
    let mut out = Computed::default();
    for f in files {
        let part = compute_from_csv(f)
            .with_context(|| format!("failed in file: {}", f.display()))?;
        merge(&mut out, part);
    }
    Ok(out)
}

fn merge(dst: &mut Computed, src: Computed) {
    for (k, v) in src.wins {
        *dst.wins.entry(k).or_insert(0) += v;
    }
    for (k, v) in src.losses {
        *dst.losses.entry(k).or_insert(0) += v;
    }
}

pub fn compute_from_csv(path: &Path) -> Result<Computed> {
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_path(path)
        .with_context(|| format!("failed to open csv: {}", path.display()))?;

    let mut out = Computed::default();

    for rec in rdr.deserialize::<MatchRow>() {
        let row = rec.context("failed to parse row")?;

        let w = row.winner_name.trim();
        let l = row.loser_name.trim();

        if !w.is_empty() {
            *out.wins.entry(w.to_string()).or_insert(0) += 1;
        }
        if !l.is_empty() {
            *out.losses.entry(l.to_string()).or_insert(0) += 1;
        }
    }

    Ok(out)
}

pub fn write_csvs(c: &Computed, out_dir: &PathBuf, top: usize, min_matches: u32) -> Result<()> {
    write_pairs_i64(out_dir.join("top_wins.csv"), &c.top_wins(top), "player", "wins")?;
    write_pairs_i64(
        out_dir.join("top_losses.csv"),
        &c.top_losses(top),
        "player",
        "losses",
    )?;
    write_pairs_f64(
        out_dir.join("top_winrate.csv"),
        &c.top_winrate(top, min_matches),
        "player",
        "winrate",
    )?;
    Ok(())
}

fn write_pairs_i64(path: PathBuf, rows: &[(String, i64)], c1: &str, c2: &str) -> Result<()> {
    let mut wtr =
        csv::Writer::from_path(&path).with_context(|| format!("failed to create: {}", path.display()))?;
    wtr.write_record([c1, c2])?;
    for (p, v) in rows {
        wtr.write_record([p, &v.to_string()])?;
    }
    wtr.flush()?;
    Ok(())
}

fn write_pairs_f64(path: PathBuf, rows: &[(String, f64)], c1: &str, c2: &str) -> Result<()> {
    let mut wtr =
        csv::Writer::from_path(&path).with_context(|| format!("failed to create: {}", path.display()))?;
    wtr.write_record([c1, c2])?;
    for (p, v) in rows {
        wtr.write_record([p, &format!("{:.4}", v)])?;
    }
    wtr.flush()?;
    Ok(())
}

fn top_n_map(m: &HashMap<String, u32>, n: usize) -> Vec<(String, i64)> {
    let mut v: Vec<(String, i64)> = m.iter().map(|(k, v)| (k.clone(), *v as i64)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.truncate(n);
    v
}

#[derive(Tabled)]
struct RowI64 {
    rank: usize,
    player: String,
    value: i64,
}

#[derive(Tabled)]
struct RowF64 {
    rank: usize,
    player: String,
    winrate: String,
    matches: u32,
}

pub fn print_tables(c: &Computed, top: usize, min_matches: u32) {
    let wins = c.top_wins(top);
    let losses = c.top_losses(top);
    let winrate = c.top_winrate(top, min_matches);

    let wins_rows: Vec<RowI64> = wins
        .iter()
        .enumerate()
        .map(|(i, (p, v))| RowI64 {
            rank: i + 1,
            player: p.clone(),
            value: *v,
        })
        .collect();

    let losses_rows: Vec<RowI64> = losses
        .iter()
        .enumerate()
        .map(|(i, (p, v))| RowI64 {
            rank: i + 1,
            player: p.clone(),
            value: *v,
        })
        .collect();

    let winrate_rows: Vec<RowF64> = winrate
        .iter()
        .enumerate()
        .map(|(i, (p, wr))| RowF64 {
            rank: i + 1,
            player: p.clone(),
            winrate: format!("{:.2}%", wr * 100.0),
            matches: c.total_matches(p),
        })
        .collect();

    println!("\nTop wins\n{}", Table::new(wins_rows));
    println!("\nTop losses\n{}", Table::new(losses_rows));
    println!(
        "\nTop win rate (min matches = {})\n{}",
        min_matches,
        Table::new(winrate_rows)
    );
}
