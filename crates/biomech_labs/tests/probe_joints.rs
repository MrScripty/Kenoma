//! Temporary: prints lab readouts for the numbers quoted in the chapters.
//!
//! SPEC is a list of cases separated by `|`; each is `lab:control=value,...@seconds`.
//! FILTER keeps only readouts whose label contains one of its `|`-separated parts.
//! SERIES names a `plot/series-prefix` whose points are printed.
#![allow(clippy::indexing_slicing)]
use biomech_labs::create;
use std::error::Error;

#[test]
fn probe() -> Result<(), Box<dyn Error>> {
    let spec = std::env::var("SPEC").unwrap_or_default();
    let filter = std::env::var("FILTER").unwrap_or_default();
    let wanted: Vec<&str> = filter.split('|').filter(|part| !part.is_empty()).collect();
    let shown_series = std::env::var("SERIES").unwrap_or_default();
    for case in spec.split('|').filter(|case| !case.is_empty()) {
        let (head, seconds) = case.split_once('@').unwrap_or((case, "0"));
        let (name, settings) = head.split_once(':').unwrap_or((head, ""));
        let mut lab = create(name)?;
        for pair in settings.split(',').filter(|pair| !pair.is_empty()) {
            let (control, value) = pair.split_once('=').ok_or("control=value")?;
            lab.set(control, value.parse()?)?;
        }
        let seconds: f64 = seconds.parse()?;
        if seconds > 0.0 {
            lab.advance(seconds)?;
        }
        let frame = lab.frame();
        println!("--- {case} | {}", frame.notice);
        for r in &frame.readouts {
            if wanted.is_empty() || wanted.iter().any(|part| r.label.contains(part)) {
                println!("    {} = {:.4} {}", r.label, r.value, r.unit);
            }
        }
        if let Some((plot, prefix)) = shown_series.split_once('/') {
            for p in frame.plots.iter().filter(|p| p.name == plot) {
                for s in p.series.iter().filter(|s| s.label.starts_with(prefix)) {
                    let text: Vec<String> = s
                        .points
                        .iter()
                        .map(|p| format!("({:.1}, {:.3})", p[0], p[1]))
                        .collect();
                    println!("    {}: {}", s.label, text.join(" "));
                }
            }
        }
    }
    Ok(())
}
