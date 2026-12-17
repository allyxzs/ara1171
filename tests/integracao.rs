
use ara1171::nucleo::{assess, Place};
use ara1171::web;
#[test] fn demo_place_scores_high() { let r = assess(&Place::default()); assert_eq!(r.score, 92); assert_eq!(r.grade, "welcoming"); }
#[test] fn inaccessible_place_scores_low() {
    let p = Place { step_free: false, ramp_slope_pct: 18.0, door_width_cm: 62.0, accessible_toilet: false,
        tactile_paving: false, handrails: false, elevator_or_ground: false, reserved_parking: false,
        counter_height_cm: 110.0, clear_signage: false, name: "Old shop".into() };
    let r = assess(&p); assert!(r.score < 10); assert_eq!(r.grade, "hard_to_use"); assert!(r.barriers.len() >= 8);
}
#[test] fn categories_bounded() { for (_, v) in assess(&Place::default()).categories { assert!((0..=100).contains(&v)); } }
#[test] fn json_roundtrip() { let p = web::place_from(r#"{"name":"X","door_width_cm":70,"step_free":false}"#);
    assert_eq!(p.name, "X"); assert_eq!(p.door_width_cm, 70.0); assert!(!p.step_free); }
#[test] fn result_json_trilingual() {
    for l in ["en", "pt", "es"] { let j = web::result_json(&Place::default(), l);
        assert!(j.contains("\"score\":92"), "{}", j); }
    assert!(web::result_json(&Place::default(), "pt").contains("acolhedor"));
    assert!(web::result_json(&Place::default(), "es").contains("acogedor"));
}
#[test] fn page_trilingual_selector_localstorage() {
    let p = web::page();
    assert!(p.contains("localStorage.getItem('ara1171-lang')"));
    assert!(p.contains("data-lang=\"en\"") && p.contains("data-lang=\"pt\"") && p.contains("data-lang=\"es\""));
    for key in ["run", "demo", "result", "waiting", "disclaimer", "privacy", "lang", "score", "title", "subtitle", "f_name", "f_step_free", "f_ramp_slope_pct", "f_door_width_cm", "f_accessible_toilet", "f_tactile_paving", "f_handrails", "f_elevator_or_ground", "f_reserved_parking", "f_counter_height_cm", "f_clear_signage", "note"] { assert_eq!(p.matches(&format!("\"{}\":", key)).count(), 3, "key {}", key); }
}
#[test] fn readmes_exist_and_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let s = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {}", f));
        assert!(s.contains("README.pt-BR.md") && s.contains("README.es.md") && s.contains("assets/demo.gif"));
    }
}
#[test] fn grafico_deterministic() { assert_eq!(ara1171::grafico::svg(), ara1171::grafico::svg()); }
