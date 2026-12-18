//! Mushroom observation notebook core: completeness + danger flags.
//! Deliberately NEVER assesses edibility. Zero external crates.
use crate::json::{escape, fmt_num, get_number, get_string};

#[derive(Debug, Clone)]
pub struct Input {
    pub habitat: String,
    pub cap: String,
    pub gills: String,
    pub spore_print: String,
    pub smell: String,
    pub lookalikes: String,
    pub expert: String,
    pub photos: f64,
}

#[derive(Debug, Clone)]
pub struct PlanResult {
    pub completeness_pct: f64,
    pub risk_level: String,
    pub red_flags: f64,
    pub missing_checks: Vec<String>,
    pub verdict: String,
    pub edibility: String,
    pub warnings: Vec<String>,
}

pub fn demo_input() -> Input {
    Input {
        habitat: "oak_woodland".into(), cap: "brown".into(), gills: "pink".into(),
        spore_print: "brown".into(), smell: "mushroomy".into(),
        lookalikes: "checked".into(), expert: "not_consulted".into(), photos: 6.0,
    }
}

pub fn parse_input(src: &str) -> Result<Input, String> {
    let s = |k: &str| get_string(src, k).ok_or_else(|| format!("missing {}", k));
    Ok(Input {
        habitat: s("habitat")?, cap: s("cap")?, gills: s("gills")?,
        spore_print: s("spore_print")?, smell: s("smell")?,
        lookalikes: s("lookalikes")?, expert: s("expert")?,
        photos: get_number(src, "photos").ok_or("missing photos")?,
    })
}

fn check(field: &str, value: &str, allowed: &[&str]) -> Result<(), String> {
    if allowed.contains(&value) { Ok(()) }
    else { Err(format!("invalid {}: {}", field, value)) }
}

pub fn plan(input: &Input) -> Result<PlanResult, String> {
    check("habitat", &input.habitat, &["oak_woodland", "pine_forest", "meadow", "garden", "dead_wood"])?;
    check("cap", &input.cap, &["brown", "white", "red", "yellow", "grey"])?;
    check("gills", &input.gills, &["white", "pink", "brown", "none_pores"])?;
    check("spore_print", &input.spore_print, &["not_done", "white", "pink", "brown", "black"])?;
    check("smell", &input.smell, &["none_recorded", "mushroomy", "almond", "chemical", "foul"])?;
    check("lookalikes", &input.lookalikes, &["not_checked", "checked"])?;
    check("expert", &input.expert, &["not_consulted", "consulted"])?;
    if !(0.0..=50.0).contains(&input.photos) {
        return Err("photos must be between 0 and 50".into());
    }
    // Completeness of the observation record (NOT a safety score).
    let mut score = 10.0 + 10.0 + 15.0; // habitat + cap + gills recorded
    let mut missing: Vec<String> = Vec::new();
    if input.spore_print != "not_done" { score += 20.0; } else { missing.push("missing_spore_print".into()); }
    if input.smell != "none_recorded" { score += 10.0; } else { missing.push("missing_smell".into()); }
    if input.lookalikes == "checked" { score += 20.0; } else { missing.push("missing_lookalikes".into()); }
    if input.expert == "consulted" { score += 10.0; } else { missing.push("missing_expert".into()); }
    if input.photos >= 3.0 { score += 5.0; }
    else if input.photos >= 1.0 { score += 2.0; missing.push("few_photos".into()); }
    else { missing.push("few_photos".into()); }

    let mut warnings: Vec<String> = vec!["never_eat".into(), "expert_local".into(), "toxic_lookalikes".into()];
    let mut red_flags = 0.0;
    if input.gills == "white" && input.spore_print == "white" {
        red_flags += 1.0; warnings.push("white_gills_spore".into());
    }
    if input.cap == "red" { red_flags += 1.0; warnings.push("red_cap".into()); }
    if input.smell == "chemical" || input.smell == "foul" {
        red_flags += 1.0; warnings.push("bad_smell".into());
    }
    Ok(PlanResult {
        completeness_pct: score,
        risk_level: if red_flags > 0.0 { "high".into() } else { "unverified".into() },
        red_flags,
        missing_checks: missing,
        verdict: "never_eat_on_app_advice".into(),
        edibility: "not_assessed".into(),
        warnings,
    })
}

fn arr(items: &[String]) -> String {
    let inner: Vec<String> = items.iter().map(|s| format!("\"{}\"", escape(s))).collect();
    format!("[{}]", inner.join(", "))
}

fn fields(r: &PlanResult) -> Vec<(String, String)> {
    vec![
        ("completeness_pct".into(), fmt_num(r.completeness_pct)),
        ("risk_level".into(), format!("\"{}\"", r.risk_level)),
        ("red_flags".into(), fmt_num(r.red_flags)),
        ("missing_checks".into(), arr(&r.missing_checks)),
        ("verdict".into(), format!("\"{}\"", r.verdict)),
        ("edibility".into(), format!("\"{}\"", r.edibility)),
        ("warnings".into(), arr(&r.warnings)),
    ]
}

pub fn result_json(r: &PlanResult) -> String {
    let parts: Vec<String> = fields(r).iter().map(|(k, v)| format!("\"{}\":{}", k, v)).collect();
    format!("{{{}}}", parts.join(","))
}

pub fn result_json_pretty(r: &PlanResult) -> String {
    let parts: Vec<String> = fields(r).iter().map(|(k, v)| format!("  \"{}\": {}", k, v)).collect();
    format!("{{\n{}\n}}", parts.join(",\n"))
}
