// src/plot.rs
use anyhow::Result;
use plotters::prelude::*;
use std::path::Path;

/// Estilo consistente para gráficos:
/// - fundo branco
/// - grade leve
/// - labels grandes
/// - valores anotados
pub fn barh_i64(
    out_png: &Path,
    title: &str,
    x_label: &str,
    categories: &[String],
    values: &[i64],
) -> Result<()> {
    let n = categories.len().min(values.len());
    let categories = &categories[..n];
    let values = &values[..n];

    let root = BitMapBackend::new(out_png, (1400, 900)).into_drawing_area();
    root.fill(&WHITE)?;

    let root = root.margin(20, 20, 20, 20);

    let max_val = values.iter().copied().max().unwrap_or(0).max(1);
    let x_max = (max_val as f64 * 1.10).ceil() as i64;

    let mut chart = ChartBuilder::on(&root)
        .caption(title, ("sans-serif", 44))
        .margin(20)
        .x_label_area_size(70)
        .y_label_area_size(380)
        .build_cartesian_2d(0i64..x_max, 0i32..(n as i32))?;

    chart
        .configure_mesh()
        .disable_mesh()
        .x_desc(x_label)
        .x_label_style(("sans-serif", 26))
        .y_labels(0)
        .axis_style(RGBColor(80, 80, 80))
        .draw()?;

    // grade vertical leve (10 divisões)
    for k in 0..=10 {
        let x = (x_max as f64 * (k as f64 / 10.0)).round() as i64;
        chart.draw_series(std::iter::once(PathElement::new(
            vec![(x, 0), (x, n as i32)],
            RGBColor(235, 235, 235),
        )))?;
    }

    for (i, (name, v)) in categories.iter().zip(values.iter()).enumerate() {
        let y0 = i as i32;
        let y1 = y0 + 1;

        chart.draw_series(std::iter::once(Rectangle::new(
            [(0, y0), (*v, y1)],
            RGBColor(40, 120, 220).filled(),
        )))?;

        chart.draw_series(std::iter::once(Text::new(
            format!("{v}"),
            (*v + (x_max / 200).max(2), y0),
            ("sans-serif", 22).into_font().color(&BLACK),
        )))?;

        chart.draw_series(std::iter::once(Text::new(
            name.clone(),
            (-(x_max / 25).max(10), y0),
            ("sans-serif", 24).into_font().color(&BLACK),
        )))?;
    }

    root.present()?;
    Ok(())
}

pub fn barh_f64_percent(
    out_png: &Path,
    title: &str,
    x_label: &str,
    categories: &[String],
    values: &[f64],
) -> Result<()> {
    let n = categories.len().min(values.len());
    let categories = &categories[..n];
    let values = &values[..n];

    let root = BitMapBackend::new(out_png, (1400, 900)).into_drawing_area();
    root.fill(&WHITE)?;

    let root = root.margin(20, 20, 20, 20);

    let max_val = values.iter().copied().fold(0.0_f64, f64::max).max(0.01);
    let x_max = (max_val * 1.10).min(1.0).max(0.01);

    let mut chart = ChartBuilder::on(&root)
        .caption(title, ("sans-serif", 44))
        .margin(20)
        .x_label_area_size(70)
        .y_label_area_size(380)
        .build_cartesian_2d(0.0f64..x_max, 0i32..(n as i32))?;

    chart
        .configure_mesh()
        .disable_mesh()
        .x_desc(x_label)
        .x_label_style(("sans-serif", 26))
        .y_labels(0)
        .axis_style(RGBColor(80, 80, 80))
        .x_label_formatter(&|x| format!("{:.0}%", x * 100.0))
        .draw()?;

    for k in 0..=10 {
        let x = x_max * (k as f64 / 10.0);
        chart.draw_series(std::iter::once(PathElement::new(
            vec![(x, 0), (x, n as i32)],
            RGBColor(235, 235, 235),
        )))?;
    }

    for (i, (name, v)) in categories.iter().zip(values.iter()).enumerate() {
        let y0 = i as i32;
        let y1 = y0 + 1;

        chart.draw_series(std::iter::once(Rectangle::new(
            [(0.0, y0), (*v, y1)],
            RGBColor(40, 120, 220).filled(),
        )))?;

        chart.draw_series(std::iter::once(Text::new(
            format!("{:.1}%", v * 100.0),
            ((*v + (x_max / 200.0).max(0.002)), y0),
            ("sans-serif", 22).into_font().color(&BLACK),
        )))?;

        chart.draw_series(std::iter::once(Text::new(
            name.clone(),
            (-(x_max / 25.0).max(0.02), y0),
            ("sans-serif", 24).into_font().color(&BLACK),
        )))?;
    }

    root.present()?;
    Ok(())
}
