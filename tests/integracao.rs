use ara1975::grafico::grafico_svg;
use ara1975::nucleo::{demo_input, parse_input, plan, Input};

fn base() -> Input { demo_input() }

#[test]
fn demo_record_is_90_and_never_edible_advice() {
    let r = plan(&demo_input()).unwrap();
    assert_eq!(r.completeness_pct, 90.0);
    assert_eq!(r.red_flags, 0.0);
    assert_eq!(r.risk_level, "unverified");
    assert_eq!(r.verdict, "never_eat_on_app_advice");
    assert_eq!(r.edibility, "not_assessed");
    assert!(r.warnings.iter().any(|w| w == "never_eat"));
    assert!(r.warnings.iter().any(|w| w == "expert_local"));
    assert_eq!(r.missing_checks, vec!["missing_expert".to_string()]);
}

#[test]
fn complete_record_still_not_edibility() {
    let mut i = base();
    i.expert = "consulted".into();
    let r = plan(&i).unwrap();
    assert_eq!(r.completeness_pct, 100.0);
    assert_eq!(r.verdict, "never_eat_on_app_advice");
    assert_eq!(r.edibility, "not_assessed");
}

#[test]
fn danger_signs_raise_red_flags() {
    let mut i = base();
    i.gills = "white".into();
    i.spore_print = "white".into();
    i.cap = "red".into();
    i.smell = "chemical".into();
    let r = plan(&i).unwrap();
    assert_eq!(r.red_flags, 3.0);
    assert_eq!(r.risk_level, "high");
    assert!(r.warnings.iter().any(|w| w == "white_gills_spore"));
}

#[test]
fn missing_checks_listed() {
    let mut i = base();
    i.spore_print = "not_done".into();
    i.lookalikes = "not_checked".into();
    i.smell = "none_recorded".into();
    i.photos = 0.0;
    let r = plan(&i).unwrap();
    assert_eq!(r.completeness_pct, 35.0);
    assert_eq!(r.missing_checks.len(), 5);
}

#[test]
fn validation_and_parse() {
    let mut i = base();
    i.cap = "purple".into();
    assert!(plan(&i).is_err());
    let mut i = base();
    i.photos = 99.0;
    assert!(plan(&i).is_err());
    let parsed = parse_input(r#"{"habitat":"meadow","cap":"white","gills":"white","spore_print":"white","smell":"foul","lookalikes":"not_checked","expert":"not_consulted","photos":1}"#).unwrap();
    let r = plan(&parsed).unwrap();
    assert_eq!(r.red_flags, 2.0);
    assert!(parse_input("{}").is_err());
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg"));
}

#[test]
fn page_i18n_parity_and_readmes() {
    let page = ara1975::web::PAGE;
    assert!(page.contains("localStorage"));
    for lab in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(page.contains(lab), "{}", lab);
    }
    // same key set in the three dictionaries: count occurrences per language block
    let raw = page.split("var I18N=").nth(1).unwrap().split(";\nvar FIELDS").next().unwrap();
    let mut counts = Vec::new();
    for lang in ["\"en\": {", "\"pt\": {", "\"es\": {"] {
        let start = raw.find(lang).unwrap() + lang.len();
        let rest = &raw[start..];
        let end = rest.find("}, \"").unwrap_or(rest.len() - 1);
        counts.push(rest[..end].matches("\": \"").count());
    }
    assert_eq!(counts[0], counts[1]);
    assert_eq!(counts[1], counts[2]);
    assert!(counts[0] > 20);
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(name).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(other), "{} -> {}", name, other);
        }
    }
}
