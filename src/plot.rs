use anyhow::Result;
use plotters::prelude::*;
use plotters::style::FontStyle;
use std::path::Path;

use crate::stats::Computed;

pub fn write_all_plots(
    c: &Computed,
    top: usize,
    min_matches: u32,
    out_png_wins: &Path,
    out_png_losses: &Path,
    out_png_wr: &Path,
) -> Result<()> {
    let wins = c.top_wins(top);
    let losses = c.top_losses(top);
    let wr = c.top_winrate(top, min_matches);

    barh_i64_bi(
        out_png_wins,
        &format!("Top {top} Wins"),
        &format!("Minimum matches: {min_matches}"),
        "Wins",
        &wins,
    )?;

    barh_i64_bi(
        out_png_losses,
        &format!("Top {top} Losses"),
        &format!("Minimum matches: {min_matches}"),
        "Losses",
        &losses,
    )?;

    barh_f64_percent_bi(
        out_png_wr,
        &format!("Top {top} Win Rate"),
        &format!("Minimum matches: {min_matches}"),
        "Win rate",
        &wr,
    )?;

    Ok(())
}

/// BI-like style (static PNG):
/// - top header (title + subtitle)
/// - better margins
/// - readable y labels
/// - subtle vertical grid
/// - value labels aligned
fn barh_i64_bi(
    out_png: &Path,
    title: &str,
    subtitle: &str,
    x_label: &str,
    rows: &[(String, i64)],
) -> Result<()> {
    let n = rows.len().max(1);

    // Higher res for clarity
    let w: u32 = 1600;
    let h: u32 = 950;

    let root = BitMapBackend::new(out_png, (w, h)).into_drawing_area();
    root.fill(&WHITE)?;

    // Split: header + chart
    let (header, body) = root.split_vertically(130);
    header.fill(&WHITE)?;
    body.fill(&WHITE)?;

    // Header text
    header.draw_text(
        title,
        &TextStyle::from(("sans-serif", 44).into_font().style(FontStyle::Bold))
            .color(&BLACK),
        (50, 35),
    )?;
    header.draw_text(
        subtitle,
        &TextStyle::from(("sans-serif", 24).into_font()).color(&RGBColor(90, 90, 90)),
        (50, 85),
    )?;

    // Prepare vectors (reverse for top-to-bottom ordering)
    let cats: Vec<String> = rows.iter().map(|(p, _)| p.clone()).rev().collect();
    let vals: Vec<i64> = rows.iter().map(|(_, v)| *v).rev().collect();

    let max_val = vals.iter().copied().max().unwrap_or(0).max(1);
    let x_max = ((max_val as f64) * 1.12).ceil() as i64;

    // Leave enough space for labels on the left
    let left_label_area = 420;
    let bottom_area = 70;
    let top_area = 20;

    let mut chart = ChartBuilder::on(&body)
        .margin_left(30)
        .margin_right(35)
        .margin_top(top_area)
        .margin_bottom(25)
        .x_label_area_size(bottom_area)
        .y_label_area_size(left_label_area)
        .build_cartesian_2d(0i64..x_max, 0i32..(n as i32))?;

    // Clone cats for the formatter closure (fixes E0382)
    let cats_for_fmt = cats.clone();

    chart
        .configure_mesh()
        .disable_mesh()
        .x_desc(x_label)
        .x_label_style(("sans-serif", 24))
        .y_labels(n)
        .y_label_style(("sans-serif", 22))
        .y_label_formatter(&move |y| {
            let i = (*y as usize).min(cats_for_fmt.len().saturating_sub(1));
            cats_for_fmt[i].clone()
        })
        .axis_style(RGBColor(120, 120, 120))
        .draw()?;

    // Subtle vertical grid
    for k in 0..=10 {
        let x = (x_max as f64 * (k as f64 / 10.0)).round() as i64;
        chart.draw_series(std::iter::once(PathElement::new(
            vec![(x, 0), (x, n as i32)],
            RGBColor(235, 235, 235),
        )))?;
    }

    // Bars
    for (i, v) in vals.iter().enumerate() {
        let y0 = i as i32;
        let y1 = y0 + 1;

        chart.draw_series(std::iter::once(Rectangle::new(
            [(0, y0), (*v, y1)],
            RGBColor(46, 125, 220).filled(),
        )))?;

        // Value label slightly to the right of the bar end
        let dx = (x_max / 120).max(2);
        chart.draw_series(std::iter::once(Text::new(
            format!("{v}"),
            (*v + dx, y0),
            ("sans-serif", 20).into_font().color(&BLACK),
        )))?;
    }

    root.present()?;
    Ok(())
}

fn barh_f64_percent_bi(
    out_png: &Path,
    title: &str,
    subtitle: &str,
    x_label: &str,
    rows: &[(String, f64)],
) -> Result<()> {
    let n = rows.len().max(1);

    let w: u32 = 1600;
    let h: u32 = 950;

    let root = BitMapBackend::new(out_png, (w, h)).into_drawing_area();
    root.fill(&WHITE)?;

    let (header, body) = root.split_vertically(130);
    header.fill(&WHITE)?;
    body.fill(&WHITE)?;

    header.draw_text(
        title,
        &TextStyle::from(("sans-serif", 44).into_font().style(FontStyle::Bold))
            .color(&BLACK),
        (50, 35),
    )?;
    header.draw_text(
        subtitle,
        &TextStyle::from(("sans-serif", 24).into_font()).color(&RGBColor(90, 90, 90)),
        (50, 85),
    )?;

    let cats: Vec<String> = rows.iter().map(|(p, _)| p.clone()).rev().collect();
    let vals: Vec<f64> = rows.iter().map(|(_, v)| *v).rev().collect();

    let max_val = vals.iter().copied().fold(0.0_f64, f64::max).max(0.01);
    let x_max = (max_val * 1.12).min(1.0).max(0.01);

    let left_label_area = 420;
    let bottom_area = 70;
    let top_area = 20;

    let mut chart = ChartBuilder::on(&body)
        .margin_left(30)
        .margin_right(35)
        .margin_top(top_area)
        .margin_bottom(25)
        .x_label_area_size(bottom_area)
        .y_label_area_size(left_label_area)
        .build_cartesian_2d(0.0f64..x_max, 0i32..(n as i32))?;

    let cats_for_fmt = cats.clone();

    chart
        .configure_mesh()
        .disable_mesh()
        .x_desc(x_label)
        .x_label_style(("sans-serif", 24))
        .y_labels(n)
        .y_label_style(("sans-serif", 22))
        .y_label_formatter(&move |y| {
            let i = (*y as usize).min(cats_for_fmt.len().saturating_sub(1));
            cats_for_fmt[i].clone()
        })
        .x_label_formatter(&|x| format!("{:.0}%", x * 100.0))
        .axis_style(RGBColor(120, 120, 120))
        .draw()?;

    for k in 0..=10 {
        let x = x_max * (k as f64 / 10.0);
        chart.draw_series(std::iter::once(PathElement::new(
            vec![(x, 0), (x, n as i32)],
            RGBColor(235, 235, 235),
        )))?;
    }

    for (i, v) in vals.iter().enumerate() {
        let y0 = i as i32;
        let y1 = y0 + 1;

        chart.draw_series(std::iter::once(Rectangle::new(
            [(0.0, y0), (*v, y1)],
            RGBColor(46, 125, 220).filled(),
        )))?;

        let dx = (x_max / 120.0).max(0.002);
        chart.draw_series(std::iter::once(Text::new(
            format!("{:.1}%", v * 100.0),
            (*v + dx, y0),
            ("sans-serif", 20).into_font().color(&BLACK),
        )))?;
    }

    root.present()?;
    Ok(())
}
