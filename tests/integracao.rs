use ara2019::grafico::grafico;
use ara2019::json;
use ara2019::nucleo::{analyze, demo, to_json};
use ara2019::pagina::PAGE;
#[test]
fn demo_shape() {
    let d = demo();
    assert_eq!(d.items.len(), 5);
    assert!(d.items.iter().all(|r| (0.0..=100.0).contains(&r.score)));
    assert!(to_json(&d).contains("\"agent\":\"ara2019\""));
}
#[test]
fn validation() {
    assert!(analyze(&json::Value::Arr(vec![])).is_err());
    let bad = json::parse(r#"{"items": [{"name": "x", "throughput_per_hour": -1, "temp_control_pct": -1, "timing_variance_s": -1, "hygiene_pct": -1}]}"#).unwrap();
    assert!(analyze(bad.get("items").unwrap()).is_err());
    let missing = json::parse(r#"{"items":[{"name":"x"}]}"#).unwrap();
    assert!(analyze(missing.get("items").unwrap()).is_err());
}
#[test]
fn grafico_deterministic_and_matches_asset() {
    assert_eq!(grafico(), grafico());
    let asset = std::fs::read_to_string("assets/grafico.svg").unwrap();
    assert_eq!(asset, grafico());
}
#[test]
fn i18n_three_languages_same_keys() {
    for lang in ["\"en\"", "\"pt\"", "\"es\""] { assert!(PAGE.contains(lang), "missing {}", lang); }
    for key in ["title", "slogan", "demo", "run", "derivedLabel", "f1", "f2", "f3", "f4", "disclaimer"] {
        assert_eq!(PAGE.matches(&format!("\"{}\":", key)).count(), 3, "key {}", key);
    }
    assert!(PAGE.contains("localStorage") && PAGE.contains("data-lang=\"pt\""));
}
#[test]
fn readmes_and_assets() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        assert!(txt.contains("README.pt-BR.md") && txt.contains("demo.gif"), "{}", f);
    }
    for f in ["assets/logo.svg", "assets/print.png", "assets/demo.gif", "assets/grafico.svg"] {
        assert!(std::fs::metadata(f).unwrap().len() > 100, "{}", f);
    }
}
